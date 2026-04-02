use crate::app::AppState;
use crate::core::models::HttpLog;
use rand::seq::SliceRandom;
use rand::Rng;
use rand::SeedableRng;
use rand::rngs::StdRng;
use std::sync::Arc;
use std::time::Duration;
use tokio::time::interval;
use tracing::info;

pub async fn run_demo_proxy(state: Arc<AppState>) {
    info!("Starting demo proxy - generating fake traffic");

    let domains = vec![
        "api.example.com",
        "cdn.example.com",
        "auth.service.com",
        "api.stripe.com",
        "maps.googleapis.com",
        "api.weather.service",
        "analytics.google.com",
        "telemetry.app.com",
        "suspicious-tracker.net",
        "data-collector.io",
    ];

    let paths = vec![
        "/api/users",
        "/api/auth/login",
        "/api/products",
        "/api/config",
        "/api/notifications",
        "/api/search",
        "/api/feed",
        "/api/reports/generate",
        "/assets/app.js",
        "/assets/style.css",
        "/health",
        "/graphql",
        "/webhook",
        "/admin",
        "/login",
        "/register",
    ];

    let methods = vec!["GET", "POST", "PUT", "DELETE", "PATCH"];

    let mut rng = StdRng::from_entropy();
    let mut ticker = interval(Duration::from_millis(500));

    loop {
        ticker.tick().await;

        let method = methods.choose(&mut rng).unwrap().to_string();
        let domain = domains.choose(&mut rng).unwrap().to_string();
        let path = paths.choose(&mut rng).unwrap().to_string();

        let status = generate_realistic_status(&mut rng, &domain, &path);
        let duration_ms = rng.gen_range(10..2500);
        let req_size = if method == "POST" || method == "PUT" {
            rng.gen_range(0..8192)
        } else {
            0
        };
        let resp_size = rng.gen_range(64..51200);

        let log = HttpLog::new(
            method,
            path,
            status,
            duration_ms,
            domain,
            req_size,
            resp_size,
        );

        state.add_log(log).await;
    }
}

#[allow(dead_code)]
pub fn generate_realistic_status<R: Rng>(rng: &mut R, domain: &str, path: &str) -> u16 {
    let base_probability = rng.gen::<f64>();

    // Suspicious domains more likely to have errors
    if domain.contains("suspicious") || domain.contains("tracker") || domain.contains("collector") {
        if base_probability < 0.3 {
            return 200;
        } else if base_probability < 0.5 {
            return 404;
        } else if base_probability < 0.7 {
            return 500;
        } else {
            return 403;
        }
    }

    // Admin paths more likely to return 403
    if path.contains("admin") {
        if base_probability < 0.2 {
            return 200;
        } else {
            return 403;
        }
    }

    // Normal traffic mostly 200s with some errors
    if base_probability < 0.85 {
        200
    } else if base_probability < 0.90 {
        404
    } else if base_probability < 0.95 {
        500
    } else if base_probability < 0.98 {
        403
    } else {
        502
    }
}
