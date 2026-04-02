use crate::core::models::{Device, HttpLog, Insight};
use serde::{Deserialize, Serialize};
use std::collections::VecDeque;
use tokio::sync::RwLock;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Screen {
    Menu,
    HttpLogger,
    NetworkScanner,
    LogViewer,
    AIAnalysis,
    Shutdown,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppConfig {
    pub proxy_port: u16,
    pub scan_range: String,
    pub scan_ports: Vec<u16>,
    pub scan_timeout_ms: u64,
    pub gemini_api_key: Option<String>,
    pub is_demo_mode: bool,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            proxy_port: 8080,
            scan_range: "192.168.0.0/24".to_string(),
            scan_ports: vec![80, 443, 8080, 22, 21, 3306],
            scan_timeout_ms: 1000,
            gemini_api_key: std::env::var("GEMINI_API_KEY").ok(),
            is_demo_mode: false,
        }
    }
}

pub struct AppState {
    pub config: RwLock<AppConfig>,
    pub logs: RwLock<VecDeque<HttpLog>>,
    pub devices: RwLock<Vec<Device>>,
    pub insights: RwLock<Option<Insight>>,
    pub current_screen: RwLock<Screen>,
    pub is_demo_mode: bool,
    pub loading: RwLock<bool>,
    pub error: RwLock<Option<String>>,
    pub filter: RwLock<String>,
    pub filter_mode: RwLock<bool>,
    pub proxy_active: RwLock<bool>,
    pub scanner_active: RwLock<bool>,
}

impl AppState {
    pub fn new(is_demo_mode: bool) -> Self {
        let mut config = AppConfig::default();
        config.is_demo_mode = is_demo_mode;

        Self {
            config: RwLock::new(config),
            logs: RwLock::new(VecDeque::with_capacity(1000)),
            devices: RwLock::new(Vec::new()),
            insights: RwLock::new(None),
            current_screen: RwLock::new(Screen::Menu),
            is_demo_mode,
            loading: RwLock::new(false),
            error: RwLock::new(None),
            filter: RwLock::new(String::new()),
            filter_mode: RwLock::new(false),
            proxy_active: RwLock::new(false),
            scanner_active: RwLock::new(false),
        }
    }

    pub async fn add_log(&self, log: HttpLog) {
        let mut logs = self.logs.write().await;
        if logs.len() >= 1000 {
            logs.pop_front();
        }
        logs.push_back(log);
    }

    pub async fn add_device(&self, device: Device) {
        let mut devices = self.devices.write().await;
        if !devices.iter().any(|d| d.ip == device.ip) {
            devices.push(device);
        }
    }

    pub async fn set_insight(&self, insight: Insight) {
        let mut insights = self.insights.write().await;
        *insights = Some(insight);
    }

    pub async fn clear_logs(&self) {
        let mut logs = self.logs.write().await;
        logs.clear();
    }

    pub async fn clear_devices(&self) {
        let mut devices = self.devices.write().await;
        devices.clear();
    }
}
