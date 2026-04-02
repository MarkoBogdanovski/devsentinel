use anyhow::Result;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    pub proxy_port: u16,
    pub scan_range: String,
    pub scan_ports: Vec<u16>,
    pub scan_timeout_ms: u64,
    pub gemini_api_key: Option<String>,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            proxy_port: 8080,
            scan_range: "192.168.0.0/24".to_string(),
            scan_ports: vec![80, 443, 3000, 8080, 22, 5432],
            scan_timeout_ms: 500,
            gemini_api_key: std::env::var("GEMINI_API_KEY").ok(),
        }
    }
}

impl Config {
    pub fn from_env() -> Result<Self> {
        let mut config = Self::default();
        config.gemini_api_key = std::env::var("GEMINI_API_KEY").ok();
        Ok(config)
    }

    pub fn get_api_key(&self) -> Option<&str> {
        self.gemini_api_key.as_deref()
    }
}
