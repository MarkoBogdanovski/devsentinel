pub mod events;
pub mod layout;
pub mod ui;

use self::events::{Event, EventHandler};
use self::ui::Ui;
use crate::app::{AppState, Screen};
use crate::core::models::AppEvent;
use anyhow::Result;
use crossterm::{
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use ratatui::backend::CrosstermBackend;
use ratatui::Terminal;
use std::io;
use std::sync::Arc;
use tokio::sync::mpsc::UnboundedSender;
use tracing::info;

pub struct Tui {
    terminal: Terminal<CrosstermBackend<io::Stdout>>,
}

impl Tui {
    pub fn new() -> Result<Self> {
        enable_raw_mode()?;
        let mut stdout = io::stdout();
        execute!(stdout, EnterAlternateScreen)?;
        let backend = CrosstermBackend::new(stdout);
        let terminal = Terminal::new(backend)?;

        Ok(Self { terminal })
    }

    pub async fn run(
        &mut self,
        state: Arc<AppState>,
        tx: UnboundedSender<AppEvent>,
    ) -> Result<()> {
        let events = EventHandler::new();
        let ui = Ui::new();

        info!("Starting TUI");

        loop {
            let current_screen = *state.current_screen.read().await;

            // Pre-fetch all data before draw closure to avoid block_on inside
            let (logs, devices, insight, filter, filter_mode) = {
                let logs: Vec<_> = state.logs.read().await.iter().cloned().collect();
                let devices: Vec<_> = state.devices.read().await.iter().cloned().collect();
                let insight = state.insights.read().await.clone();
                let filter = state.filter.read().await.clone();
                let filter_mode = *state.filter_mode.read().await;
                (logs, devices, insight, filter, filter_mode)
            };

            // Draw UI
            self.terminal.draw(|f| {
                ui.render(f, current_screen, &logs, &devices, &insight, &filter, filter_mode);
            })?;

            // Handle quit
            if current_screen == Screen::Shutdown {
                break;
            }

            // Handle events with timeout
            if let Some(event) = events.next_event().await {
                match event {
                    Event::Key(key) => {
                        handle_key_event(key, &state, &tx, current_screen).await?;
                    }
                    Event::Mouse(_) => {}
                    Event::Resize => {}
                    Event::Tick => {}
                }
            }
        }

        Ok(())
    }
}

async fn handle_key_event(
    key: crossterm::event::KeyEvent,
    state: &Arc<AppState>,
    tx: &UnboundedSender<AppEvent>,
    current_screen: Screen,
) -> Result<()> {
    use crossterm::event::{KeyCode, KeyModifiers};

    match key.code {
        KeyCode::Char('q') | KeyCode::Esc if current_screen == Screen::Menu => {
            let _ = tx.send(AppEvent::Quit);
        }
        KeyCode::Char('q') | KeyCode::Esc if current_screen != Screen::Menu => {
            let _ = tx.send(AppEvent::NavigateTo(Screen::Menu));
        }
        KeyCode::Char('m') if current_screen != Screen::Menu => {
            let _ = tx.send(AppEvent::NavigateTo(Screen::Menu));
        }
        KeyCode::Char('c') if key.modifiers.contains(KeyModifiers::CONTROL) => {
            let _ = tx.send(AppEvent::Quit);
        }
        KeyCode::Char('s') if current_screen == Screen::Menu => {
            let _ = tx.send(AppEvent::SystemScan);
        }
        KeyCode::Char('1') => {
            let _ = tx.send(AppEvent::NavigateTo(Screen::LogViewer));
        }
        KeyCode::Char('2') => {
            let _ = tx.send(AppEvent::NavigateTo(Screen::NetworkScanner));
        }
        KeyCode::Char('3') => {
            let _ = tx.send(AppEvent::NavigateTo(Screen::AIAnalysis));
        }
        KeyCode::Char('f') if current_screen == Screen::LogViewer => {
            let mut filter_mode = state.filter_mode.write().await;
            *filter_mode = !*filter_mode;
        }
        KeyCode::Char(c) if current_screen == Screen::LogViewer => {
            let filter_mode = *state.filter_mode.read().await;
            if filter_mode {
                let mut filter = state.filter.write().await;
                filter.push(c);
            }
        }
        _ => {}
    }

    Ok(())
}

impl Drop for Tui {
    fn drop(&mut self) {
        let _ = disable_raw_mode();
        let _ = execute!(
            self.terminal.backend_mut(),
            LeaveAlternateScreen
        );
    }
}
