mod app;
mod config;
mod core;
mod demo;
mod modules;
mod tui;

use anyhow::Result;
use clap::Parser;
use std::sync::Arc;
use tokio::sync::mpsc;
use tracing_subscriber;

#[derive(Parser, Debug)]
#[command(name = "DevSentinel")]
#[command(about = "Terminal-based security and observability tool", long_about = None)]
struct Args {
    /// Run in demo mode with sample data
    #[arg(long)]
    demo: bool,
}

#[tokio::main]
async fn main() -> Result<()> {
    // Initialize tracing
    tracing_subscriber::fmt()
        .with_max_level(tracing::Level::INFO)
        .with_writer(std::io::stderr)
        .init();

    let args = Args::parse();

    // Create event channel
    let (tx, rx) = mpsc::unbounded_channel();

    // Create app state
    let app_state = Arc::new(app::AppState::new(args.demo));

    // Initialize TUI
    let mut tui = tui::Tui::new()?;

    // Spawn core event handler
    let state = Arc::clone(&app_state);
    let tx_clone = tx.clone();
    tokio::spawn(async move {
        if let Err(e) = core::event_handler::run(state, rx).await {
            eprintln!("Event handler error: {}", e);
        }
    });

    // Run TUI
    if let Err(e) = tui.run(app_state, tx_clone).await {
        eprintln!("TUI error: {}", e);
    }

    Ok(())
}
