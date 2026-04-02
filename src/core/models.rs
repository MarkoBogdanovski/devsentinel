use chrono::Utc;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HttpLog {
    pub id: String,
    pub method: String,
    pub uri: String,
    pub status: u16,
    pub headers: std::collections::HashMap<String, String>,
    pub duration_ms: u64,
    pub timestamp: String,
    pub domain: String,
    pub request_body_size: usize,
    pub response_body_size: usize,
}

impl HttpLog {
    pub fn new(
        method: String,
        uri: String,
        status: u16,
        duration_ms: u64,
        domain: String,
        request_body_size: usize,
        response_body_size: usize,
    ) -> Self {
        Self {
            id: Uuid::new_v4().to_string(),
            method,
            uri,
            status,
            headers: std::collections::HashMap::new(),
            duration_ms,
            timestamp: Utc::now().format("%Y-%m-%d %H:%M:%S").to_string(),
            domain,
            request_body_size,
            response_body_size,
        }
    }

    pub fn is_error(&self) -> bool {
        self.status >= 400
    }

    pub fn is_slow(&self) -> bool {
        self.duration_ms > 1000
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct Device {
    pub id: String,
    pub ip: String,
    pub hostname: Option<String>,
    pub mac: Option<String>,
    pub open_ports: Vec<u16>,
    pub discovered_at: String,
}

impl Device {
    pub fn new(ip: String) -> Self {
        Self {
            id: Uuid::new_v4().to_string(),
            ip,
            hostname: None,
            mac: None,
            open_ports: Vec::new(),
            discovered_at: Utc::now().format("%Y-%m-%d %H:%M:%S").to_string(),
        }
    }

    pub fn with_port(mut self, port: u16) -> Self {
        if !self.open_ports.contains(&port) {
            self.open_ports.push(port);
        }
        self
    }

    pub fn with_hostname(mut self, hostname: String) -> Self {
        self.hostname = Some(hostname);
        self
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Insight {
    pub risk: String,
    pub reason: String,
    pub recommendation: String,
    pub timestamp: String,
    pub logs_analyzed: usize,
}

impl Insight {
    pub fn new(risk: String, reason: String, recommendation: String, logs_analyzed: usize) -> Self {
        Self {
            risk,
            reason,
            recommendation,
            timestamp: Utc::now().format("%Y-%m-%d %H:%M:%S").to_string(),
            logs_analyzed,
        }
    }
}

#[derive(Debug, Clone)]
pub enum AppEvent {
    StartProxy,
    HttpLog(HttpLog),
    StartScan,
    ScanResult(Device),
    RunAIAnalysis,
    AIResult(Insight),
    NavigateTo(crate::app::Screen),
    SetLoading(bool),
    SetError(Option<String>),
    SystemScan,
    Quit,
}
