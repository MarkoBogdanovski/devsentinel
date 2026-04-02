use crate::app::AppState;
use crate::core::models::Device;
use anyhow::Result;
use std::sync::Arc;
use std::time::Duration;
use tokio::net::TcpStream;
use tokio::time::timeout;
use tracing::info;

pub async fn scan_network(state: Arc<AppState>) -> Result<()> {
    let config = state.config.read().await;
    let scan_range = config.scan_range.clone();
    let scan_ports = config.scan_ports.clone();
    let scan_timeout_ms = config.scan_timeout_ms;
    drop(config);

    info!("Starting network scan on {} with ports {:?}", scan_range, scan_ports);

    // Parse CIDR range
    let ips = generate_ips_from_cidr(&scan_range)?;
    let total_ips = ips.len();

    for (idx, ip) in ips.iter().enumerate() {
        // Update progress
        let progress = ((idx as f32 / total_ips as f32) * 100.0) as u32;
        info!("Scanning {}/{} - {} - {}%", idx + 1, total_ips, ip, progress);

        for &port in &scan_ports {
            let addr = format!("{}:{}", ip, port);
            let duration = Duration::from_millis(scan_timeout_ms);

            match timeout(duration, TcpStream::connect(&addr)).await {
                Ok(Ok(_)) => {
                    info!("Port {} open on {}", port, ip);
                    let device = Device::new(ip.to_string()).with_port(port);
                    state.add_device(device).await;
                }
                Ok(Err(_)) => {
                    // Connection refused
                }
                Err(_) => {
                    // Timeout
                }
            }
        }

        // Yield to other tasks
        tokio::task::yield_now().await;
    }

    info!("Network scan completed");
    Ok(())
}

fn generate_ips_from_cidr(cidr: &str) -> Result<Vec<String>> {
    // Simple implementation: handle /24 networks
    // Format: 192.168.0.0/24
    let parts: Vec<&str> = cidr.split('/').collect();
    if parts.len() != 2 {
        anyhow::bail!("Invalid CIDR format");
    }

    let base_ip = parts[0];
    let netmask: u8 = parts[1].parse()?;

    if netmask != 24 {
        // For simplicity, only support /24 networks
        // For full implementation, would need proper CIDR parsing
        anyhow::bail!("Only /24 networks supported");
    }

    let octets: Vec<&str> = base_ip.split('.').collect();
    if octets.len() != 4 {
        anyhow::bail!("Invalid IP format");
    }

    let first = octets[0].parse::<u8>()?;
    let second = octets[1].parse::<u8>()?;
    let third = octets[2].parse::<u8>()?;

    let mut ips = Vec::new();
    for i in 1..255 {
        ips.push(format!("{}.{}.{}.{}", first, second, third, i));
    }

    Ok(ips)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_generate_ips() {
        let ips = generate_ips_from_cidr("192.168.1.0/24").unwrap();
        assert_eq!(ips.len(), 254);
        assert_eq!(ips[0], "192.168.1.1");
        assert_eq!(ips[253], "192.168.1.254");
    }
}
