use crate::app::{AppState, Screen};
use crate::core::models::AppEvent;
use crate::demo;
use crate::modules::{ai_analyzer, http_proxy, network_scanner, system_scan};
use anyhow::Result;
use std::sync::Arc;
use tokio::sync::mpsc::UnboundedReceiver;
use tracing::info;

pub async fn run(
    state: Arc<AppState>,
    mut rx: UnboundedReceiver<AppEvent>,
) -> Result<()> {
    // Load demo data if in demo mode
    if state.is_demo_mode {
        load_demo_data(&state).await?;
    }

    while let Some(event) = rx.recv().await {
        match event {
            AppEvent::StartProxy => {
                let mut active = state.proxy_active.write().await;
                if *active {
                    info!("Proxy already active");
                } else {
                    *active = true;
                    drop(active);
                    if state.is_demo_mode {
                        info!("Demo mode: Starting fake traffic generator");
                        let state_clone = Arc::clone(&state);
                        tokio::spawn(async move {
                            demo::proxy::run_demo_proxy(state_clone).await;
                        });
                    } else {
                        info!("Starting HTTP proxy on port 8080");
                        let state_clone = Arc::clone(&state);
                        tokio::spawn(async move {
                            if let Err(e) = http_proxy::start_proxy(state_clone).await {
                                eprintln!("Proxy error: {}", e);
                            }
                        });
                    }
                }
            }
            AppEvent::HttpLog(log) => {
                info!("HTTP Log: {} {} {}", log.method, log.uri, log.status);
                state.add_log(log).await;
            }
            AppEvent::StartScan => {
                let mut active = state.scanner_active.write().await;
                if *active {
                    info!("Scanner already active");
                } else {
                    *active = true;
                    drop(active);
                    if state.is_demo_mode {
                        info!("Demo mode: Starting simulated network scan");
                        let state_clone = Arc::clone(&state);
                        tokio::spawn(async move {
                            demo::scanner::run_demo_scanner(state_clone).await;
                        });
                    } else {
                        info!("Starting network scan");
                        let state_clone = Arc::clone(&state);
                        tokio::spawn(async move {
                            if let Err(e) = network_scanner::scan_network(state_clone).await {
                                eprintln!("Scan error: {}", e);
                            }
                        });
                    }
                }
            }
            AppEvent::ScanResult(device) => {
                info!("Device discovered: {} with ports: {:?}", device.ip, device.open_ports);
                state.add_device(device).await;
            }
            AppEvent::RunAIAnalysis => {
                info!("Running AI analysis");
                let state_clone = Arc::clone(&state);
                tokio::spawn(async move {
                    if let Err(e) = ai_analyzer::analyze(state_clone).await {
                        eprintln!("AI analysis error: {}", e);
                    }
                });
            }
            AppEvent::AIResult(insight) => {
                info!("AI Result: {} - {}", insight.risk, insight.reason);
                state.set_insight(insight).await;
            }
            AppEvent::NavigateTo(screen) => {
                let mut current = state.current_screen.write().await;
                *current = screen;
                info!("Navigated to: {:?}", screen);
            }
            AppEvent::SetLoading(loading) => {
                let mut is_loading = state.loading.write().await;
                *is_loading = loading;
            }
            AppEvent::SetError(error) => {
                let mut err = state.error.write().await;
                *err = error.clone();
                if let Some(e) = error {
                    eprintln!("Error: {}", e);
                }
            }
            AppEvent::SystemScan => {
                info!("Running unified system scan");
                let state_clone = Arc::clone(&state);
                tokio::spawn(async move {
                    if let Err(e) = system_scan::run_system_scan(state_clone).await {
                        eprintln!("System scan error: {}", e);
                    }
                });
            }
            AppEvent::Quit => {
                info!("Shutdown signal received");
                let mut current = state.current_screen.write().await;
                *current = Screen::Shutdown;
                break;
            }
        }
    }

    Ok(())
}

async fn load_demo_data(state: &AppState) -> Result<()> {
    info!("Loading demo data...");

    // Load sample logs
    let logs = demo::sample_logs::get_sample_logs();
    for log in logs {
        state.add_log(log).await;
    }

    // Load sample devices
    let devices = demo::sample_devices::get_sample_devices();
    for device in devices {
        state.add_device(device).await;
    }

    info!("Demo data loaded: {} logs, {} devices", state.logs.read().await.len(), state.devices.read().await.len());

    Ok(())
}
