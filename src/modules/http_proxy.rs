use crate::app::AppState;
use crate::core::models::HttpLog;
use anyhow::Result;
use bytes::Bytes;
use http::{Request, Response, StatusCode};
use http_body_util::{BodyExt, Full};
use hyper::body::Incoming;
use hyper::server::conn::http1;
use hyper::service::service_fn;
use hyper_util::rt::TokioIo;
use std::convert::Infallible;
use std::net::SocketAddr;
use std::sync::Arc;
use tokio::net::TcpListener;
use tokio::time::Instant;
use tracing::info;

pub async fn start_proxy(state: Arc<AppState>) -> Result<()> {
    let config = state.config.read().await;
    let addr = SocketAddr::from(([127, 0, 0, 1], config.proxy_port));
    drop(config);

    info!("HTTP Proxy starting on {}", addr);

    let listener = TcpListener::bind(addr).await?;
    info!("Proxy listening on http://{}", addr);

    loop {
        let (stream, _) = listener.accept().await?;
        let state = Arc::clone(&state);

        tokio::spawn(async move {
            let io = TokioIo::new(stream);
            let service = service_fn(move |req| {
                let state = Arc::clone(&state);
                handle_request(req, state)
            });

            if let Err(err) = http1::Builder::new().serve_connection(io, service).await {
                tracing::error!("Error serving connection: {:?}", err);
            }
        });
    }
}

async fn handle_request(
    req: Request<Incoming>,
    state: Arc<AppState>,
) -> Result<Response<Full<Bytes>>, Infallible> {
    let start = Instant::now();
    let method = req.method().to_string();
    let uri = req.uri().to_string();
    let headers = req.headers().clone();

    // Extract domain from URI
    let domain = extract_domain(&uri);

    // Forward the request using reqwest
    let client = reqwest::Client::new();
    
    let mut forward_req = client
        .request(req.method().clone(), &uri);

    // Copy relevant headers
    for (name, value) in headers.iter() {
        let name_str = name.as_str();
        if should_forward_header(name_str) {
            if let Ok(val_str) = std::str::from_utf8(value.as_bytes()) {
                forward_req = forward_req.header(name_str, val_str);
            }
        }
    }

    // Collect the body
    let body_bytes = match req.collect().await {
        Ok(collected) => collected.to_bytes(),
        Err(_) => Bytes::new(),
    };
    
    let forward_req = forward_req.body(body_bytes);

    match forward_req.send().await {
        Ok(resp) => {
            let status = resp.status().as_u16();
            let duration_ms = start.elapsed().as_millis() as u64;

            // Get response body
            let body_bytes = match resp.bytes().await {
                Ok(b) => b,
                Err(_) => Bytes::new(),
            };

            // Log the request
            let log = HttpLog::new(
                method,
                uri,
                status,
                duration_ms,
                domain,
                0,
                body_bytes.len(),
            );

            state.add_log(log).await;

            // Build response
            let response = Response::builder().status(StatusCode::from_u16(status).unwrap_or(StatusCode::OK));
            
            // This is a simplified response - in a real proxy you'd copy headers back
            let response = response.body(Full::new(body_bytes)).unwrap();
            Ok(response)
        }
        Err(e) => {
            info!("Proxy request error: {}", e);
            Ok(Response::builder()
                .status(StatusCode::BAD_GATEWAY)
                .body(Full::new(Bytes::from(format!("Gateway error: {}", e))))
                .unwrap())
        }
    }
}

fn extract_domain(uri: &str) -> String {
    if let Ok(url) = url::Url::parse(uri) {
        url.host_str().unwrap_or("unknown").to_string()
    } else {
        // Try parsing as path
        uri.split('/').next().unwrap_or("unknown").to_string()
    }
}

fn should_forward_header(name: &str) -> bool {
    let skip = [
        "host",
        "connection",
        "content-length",
        "transfer-encoding",
        "proxy-authenticate",
        "proxy-authorization",
        "te",
        "trailers",
        "upgrade",
    ];

    !skip.iter().any(|h| h.eq_ignore_ascii_case(name))
}
