use crate::app::Screen;
use crate::core::models::{Device, HttpLog, Insight};
use ratatui::{
    layout::{Alignment, Constraint, Direction, Layout},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, List, ListItem, Paragraph, Table, Row},
    Frame,
};

pub struct Ui;

impl Ui {
    pub fn new() -> Self {
        Self
    }

    pub fn render(
        &self,
        f: &mut Frame,
        screen: Screen,
        logs: &[HttpLog],
        devices: &[Device],
        insight: &Option<Insight>,
        filter: &str,
        filter_mode: bool,
    ) {
        match screen {
            Screen::Menu => self.render_menu(f),
            Screen::HttpLogger => self.render_http_logger(f, logs),
            Screen::NetworkScanner => self.render_network_scanner(f, devices),
            Screen::LogViewer => self.render_log_viewer(f, logs, filter, filter_mode),
            Screen::AIAnalysis => self.render_ai_analysis(f, insight),
            Screen::Shutdown => self.render_shutdown(f),
        }
    }

    fn render_menu(&self, f: &mut Frame) {
        let chunks = Layout::default()
            .direction(Direction::Vertical)
            .constraints([Constraint::Min(0), Constraint::Length(22)])
            .split(f.size());

        // Title
        let title = Paragraph::new("🛡️  DevSentinel - Security & Observability Tool")
            .style(Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD))
            .alignment(Alignment::Center);
        f.render_widget(title, chunks[0]);

        // Menu
        let menu_items = vec![
            ("s", "Run System Scan", "Scan logs, network & HTTP traffic"),
            ("", "", ""),
            ("1", "View Logs", "All captured logs [1]"),
            ("2", "View Network", "Discovered devices [2]"),
            ("3", "View Analysis", "AI security analysis [3]"),
            ("q", "Quit", "Exit the application"),
        ];

        let mut lines = vec![
            Line::from(""),
            Line::from(vec![
                Span::styled("MENU", Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD)),
            ]),
            Line::from(""),
        ];

        for (key, title, desc) in menu_items {
            if key.is_empty() {
                lines.push(Line::from(""));
                continue;
            }

            lines.push(Line::from(vec![
                Span::styled(format!(" [{key}] "), Style::default().fg(Color::Green).add_modifier(Modifier::BOLD)),
                Span::styled(title, Style::default().fg(Color::White)),
                Span::raw("  "),
                Span::styled(format!("({})", desc), Style::default().fg(Color::DarkGray)),
            ]));
            lines.push(Line::from(""));
        }

        let menu = Paragraph::new(lines)
            .block(Block::default().borders(Borders::ALL).title(" Main Menu "))
            .style(Style::default().fg(Color::White));
        f.render_widget(menu, chunks[1]);
    }

    fn render_http_logger(&self, f: &mut Frame, logs: &[HttpLog]) {
        let chunks = Layout::default()
            .direction(Direction::Vertical)
            .constraints([Constraint::Min(0), Constraint::Length(3)])
            .split(f.size());

        let header = Row::new(vec!["Method", "Domain", "Status", "Time", "Latency"])
            .style(Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD));

        let rows: Vec<Row> = logs
            .iter()
            .rev()
            .take(20)
            .map(|log| {
                let status_color = if log.status >= 400 {
                    Color::Red
                } else if log.status >= 200 && log.status < 300 {
                    Color::Green
                } else {
                    Color::Yellow
                };

                Row::new(vec![
                    log.method.clone(),
                    log.domain.clone(),
                    Span::styled(log.status.to_string(), Style::default().fg(status_color))
                        .to_string(),
                    log.timestamp.clone(),
                    format!("{}ms", log.duration_ms),
                ])
            })
            .collect();

        let table = Table::new(
            rows,
            &[
                Constraint::Length(8),
                Constraint::Min(15),
                Constraint::Length(8),
                Constraint::Length(19),
                Constraint::Length(10),
            ],
        )
        .header(header)
        .block(Block::default().borders(Borders::ALL).title(" HTTP Logger "))
        .style(Style::default().fg(Color::White));

        f.render_widget(table, chunks[0]);

        // Footer
        let footer = Paragraph::new(format!("Total requests: {} | [Esc/m] Menu | [q] Quit", logs.len()))
            .style(Style::default().fg(Color::DarkGray))
            .alignment(Alignment::Center);
        f.render_widget(footer, chunks[1]);
    }

    fn render_network_scanner(&self, f: &mut Frame, devices: &[Device]) {
        let chunks = Layout::default()
            .direction(Direction::Vertical)
            .constraints([Constraint::Min(0), Constraint::Length(3)])
            .split(f.size());

        let items: Vec<ListItem> = devices
            .iter()
            .map(|device| {
                ListItem::new(Line::from(vec![
                    Span::styled(device.ip.clone(), Style::default().fg(Color::Cyan)),
                    Span::raw(" - Ports: "),
                    Span::styled(
                        device.open_ports.iter()
                            .map(|p| p.to_string())
                            .collect::<Vec<_>>()
                            .join(", "),
                        Style::default().fg(Color::Green),
                    ),
                ]))
            })
            .collect();

        let list = List::new(items)
            .block(Block::default().borders(Borders::ALL).title(" Network Scan "))
            .style(Style::default().fg(Color::White));

        f.render_widget(list, chunks[0]);

        let footer = Paragraph::new(format!("Devices discovered: {} | [Esc/m] Menu | [q] Quit", devices.len()))
            .style(Style::default().fg(Color::DarkGray))
            .alignment(Alignment::Center);
        f.render_widget(footer, chunks[1]);
    }

    fn render_log_viewer(&self, f: &mut Frame, logs: &[HttpLog], filter: &str, filter_mode: bool) {
        let chunks = Layout::default()
            .direction(Direction::Vertical)
            .constraints([Constraint::Min(0), Constraint::Length(3)])
            .split(f.size());

        let items: Vec<ListItem> = logs
            .iter()
            .rev()
            .take(30)
            .filter(|log| {
                if filter.is_empty() {
                    true
                } else {
                    log.method.to_lowercase().contains(&filter.to_lowercase())
                        || log.uri.to_lowercase().contains(&filter.to_lowercase())
                        || log.domain.to_lowercase().contains(&filter.to_lowercase())
                }
            })
            .map(|log| {
                ListItem::new(Line::from(vec![
                    Span::styled(&log.timestamp, Style::default().fg(Color::DarkGray)),
                    Span::raw(" "),
                    Span::styled(&log.method, Style::default().fg(Color::Cyan)),
                    Span::raw(" "),
                    Span::styled(&log.uri, Style::default().fg(Color::White)),
                    Span::raw(" "),
                    if log.is_error() {
                        Span::styled(log.status.to_string(), Style::default().fg(Color::Red))
                    } else {
                        Span::styled(log.status.to_string(), Style::default().fg(Color::Green))
                    },
                ]))
            })
            .collect();

        let title = if filter_mode {
            format!(" Log Viewer [FILTER MODE] ")
        } else {
            format!(" Log Viewer ")
        };

        let list = List::new(items)
            .block(Block::default().borders(Borders::ALL).title(title))
            .style(Style::default().fg(Color::White));

        f.render_widget(list, chunks[0]);

        let filter_text = if filter.is_empty() { "none".to_string() } else { filter.to_string() };
        let mode_indicator = if filter_mode { "[TYPING...]" } else { "[f] Filter" };
        let footer_text = format!("{} logs | Filter: '{}' {} | [Esc/m] Menu | [q] Quit", logs.len(), filter_text, mode_indicator);
        
        let footer = Paragraph::new(footer_text)
            .style(Style::default().fg(Color::DarkGray))
            .alignment(Alignment::Center);
        f.render_widget(footer, chunks[1]);
    }

    fn render_ai_analysis(&self, f: &mut Frame, insight: &Option<Insight>) {
        let chunks = Layout::default()
            .direction(Direction::Vertical)
            .constraints([Constraint::Min(0), Constraint::Length(3)])
            .split(f.size());

        let content = if let Some(insight) = insight {
            let risk_color = match insight.risk.as_str() {
                "high" => Color::Red,
                "medium" => Color::Yellow,
                _ => Color::Green,
            };

            vec![
                Line::from(""),
                Line::from(vec![
                    Span::raw("Risk Level: "),
                    Span::styled(insight.risk.clone(), Style::default().fg(risk_color).add_modifier(Modifier::BOLD)),
                ]),
                Line::from(""),
                Line::from(vec![
                    Span::raw("Reason: "),
                    Span::styled(insight.reason.clone(), Style::default().fg(Color::White)),
                ]),
                Line::from(""),
                Line::from(vec![
                    Span::raw("Recommendation: "),
                    Span::styled(insight.recommendation.clone(), Style::default().fg(Color::Cyan)),
                ]),
                Line::from(""),
                Line::from(vec![
                    Span::raw("Analyzed: "),
                    Span::styled(
                        format!("{} logs", insight.logs_analyzed),
                        Style::default().fg(Color::Green),
                    ),
                ]),
            ]
        } else {
            vec![
                Line::from(""),
                Line::from("No analysis available. Run an analysis to get started."),
                Line::from(""),
                Line::from("Press [4] or navigate to the menu to run analysis."),
            ]
        };

        let analysis = Paragraph::new(content)
            .block(Block::default().borders(Borders::ALL).title(" AI Analysis "))
            .style(Style::default().fg(Color::White));

        f.render_widget(analysis, chunks[0]);

        let footer = Paragraph::new("[Esc/m] Menu | [q] Quit")
            .style(Style::default().fg(Color::DarkGray))
            .alignment(Alignment::Center);
        f.render_widget(footer, chunks[1]);
    }

    fn render_shutdown(&self, f: &mut Frame) {
        let message = Paragraph::new("Shutting down DevSentinel...")
            .style(Style::default().fg(Color::Yellow))
            .alignment(Alignment::Center);
        f.render_widget(message, f.size());
    }
}
