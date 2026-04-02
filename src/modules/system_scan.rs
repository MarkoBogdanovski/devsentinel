use crate::app::AppState;
use crate::core::models::{Device, HttpLog, Insight};
use anyhow::Result;
use std::collections::HashMap;
use std::path::Path;
use std::sync::Arc;
use tokio::fs;
use tokio::time::{timeout, Duration, Instant};
use tracing::info;

/// Unified system scan that checks logs, network, and generates AI analysis
pub async fn run_system_scan(state: Arc<AppState>) -> Result<()> {
    info!("Starting unified system scan...");
    let start_time = Instant::now();

    // 1. Scan system logs (Apache/Nginx)
    let log_findings = scan_system_logs(&state).await?;
    info!("System log scan completed: {} findings", log_findings.len());

    // 2. Scan network
    let devices = scan_local_network(&state).await?;
    info!("Network scan completed: {} devices found", devices.len());

    // 3. Capture HTTP traffic (brief period)
    let http_logs = capture_http_traffic(&state, Duration::from_secs(30)).await?;
    info!("HTTP capture completed: {} requests captured", http_logs.len());

    // 4. Generate comprehensive analysis
    let analysis = generate_comprehensive_analysis(&log_findings, &devices, &http_logs);
    
    let insight = Insight::new(
        analysis.risk_level,
        analysis.summary,
        analysis.recommendations.join("\n"),
        log_findings.len() + devices.len() + http_logs.len(),
    );

    state.set_insight(insight).await;

    let elapsed = start_time.elapsed();
    info!("System scan completed in {:.1}s", elapsed.as_secs_f32());

    Ok(())
}

#[derive(Debug)]
struct AnalysisResult {
    risk_level: String,
    summary: String,
    recommendations: Vec<String>,
}

#[derive(Debug, Clone)]
struct LogFinding {
    source: String,
    severity: String,
    message: String,
    count: u32,
}

async fn scan_system_logs(state: &AppState) -> Result<Vec<LogFinding>> {
    let mut findings = Vec::new();
    
    // Common log paths
    let log_paths = vec![
        "/var/log/apache2/error.log",
        "/var/log/apache2/access.log",
        "/var/log/nginx/error.log",
        "/var/log/nginx/access.log",
        "/var/log/httpd/error_log",
        "/var/log/httpd/access_log",
        "/var/log/syslog",
        "/var/log/messages",
        "/var/log/auth.log",
        "/var/log/secure",
    ];

    for path in log_paths {
        if Path::new(path).exists() {
            match read_log_file(path).await {
                Ok(content) => {
                    let file_findings = analyze_log_content(path, &content);
                    findings.extend(file_findings);
                }
                Err(e) => {
                    info!("Could not read {}: {}", path, e);
                }
            }
        }
    }

    // Add findings to app state as HTTP logs for display
    for finding in &findings {
        let log = HttpLog::new(
            "SYSTEM".to_string(),
            format!("{}/{}", finding.source, finding.severity),
            if finding.severity == "ERROR" { 500 } else if finding.severity == "WARN" { 400 } else { 200 },
            0,
            finding.source.clone(),
            0,
            finding.count as usize * 100,
        );
        state.add_log(log).await;
    }

    Ok(findings)
}

async fn read_log_file(path: &str) -> Result<String> {
    let content = fs::read_to_string(path).await?;
    // Only read last 1000 lines for performance
    let lines: Vec<&str> = content.lines().collect();
    let last_lines = lines.iter().rev().take(1000).rev().cloned().collect::<Vec<_>>();
    Ok(last_lines.join("\n"))
}

fn analyze_log_content(source: &str, content: &str) -> Vec<LogFinding> {
    let mut findings = Vec::new();
    let mut error_count: HashMap<String, u32> = HashMap::new();
    let mut warn_count: HashMap<String, u32> = HashMap::new();

    for line in content.lines() {
        let line_lower = line.to_lowercase();
        
        // Error patterns
        if line_lower.contains("error") || line_lower.contains("fatal") || line_lower.contains("critical") {
            let key = extract_error_key(line);
            *error_count.entry(key).or_insert(0) += 1;
        }
        
        // Warning patterns
        if line_lower.contains("warn") || line_lower.contains("warning") {
            let key = extract_error_key(line);
            *warn_count.entry(key).or_insert(0) += 1;
        }
    }

    // Convert to findings
    for (message, count) in error_count {
        if count >= 5 { // Only report if occurs 5+ times
            findings.push(LogFinding {
                source: source.to_string(),
                severity: "ERROR".to_string(),
                message,
                count,
            });
        }
    }

    for (message, count) in warn_count {
        if count >= 10 { // Only report if occurs 10+ times
            findings.push(LogFinding {
                source: source.to_string(),
                severity: "WARN".to_string(),
                message,
                count,
            });
        }
    }

    findings
}

fn extract_error_key(line: &str) -> String {
    // Extract a simplified error key (first 50 chars after error/warning)
    let line_lower = line.to_lowercase();
    if let Some(pos) = line_lower.find("error") {
        let start = pos + 5;
        let end = (start + 50).min(line.len());
        line[start..end].trim().to_string()
    } else if let Some(pos) = line_lower.find("warn") {
        let start = pos + 4;
        let end = (start + 50).min(line.len());
        line[start..end].trim().to_string()
    } else {
        line.chars().take(50).collect()
    }
}

async fn scan_local_network(state: &AppState) -> Result<Vec<Device>> {
    let mut devices = Vec::new();
    
    // Scan common local network ranges
    let ranges = vec![
        ("192.168.1", 2u8, 20u8),
        ("10.0.0", 2u8, 20u8),
        ("172.16.0", 2u8, 10u8),
    ];

    let common_ports = vec![80, 443, 22, 21, 3306, 5432, 8080, 8443];

    for (prefix, start, end) in ranges {
        for last_octet in start..=end {
            let ip = format!("{}.{}.{}.{}", 
                prefix.split('.').nth(0).unwrap_or("192"),
                prefix.split('.').nth(1).unwrap_or("168"),
                prefix.split('.').nth(2).unwrap_or("1"),
                last_octet
            );

            let mut device = Device::new(ip.clone());
            let mut found_any = false;

            for port in &common_ports {
                if check_port_open(&ip, *port).await {
                    device = device.with_port(*port);
                    found_any = true;
                }
            }

            if found_any {
                // Try to guess hostname
                let hostname = guess_hostname(&ip, &device.open_ports);
                device = device.with_hostname(hostname);
                
                state.add_device(device.clone()).await;
                devices.push(device);
            }
        }
    }

    Ok(devices)
}

async fn check_port_open(ip: &str, port: u16) -> bool {
    let addr = format!("{}:{}", ip, port);
    timeout(Duration::from_millis(500), tokio::net::TcpStream::connect(&addr))
        .await
        .is_ok_and(|r| r.is_ok())
}

fn guess_hostname(ip: &str, ports: &[u16]) -> String {
    if ports.contains(&80) && ports.contains(&443) {
        format!("web-server-{}", ip.split('.').last().unwrap_or("0"))
    } else if ports.contains(&22) {
        format!("ssh-host-{}", ip.split('.').last().unwrap_or("0"))
    } else if ports.contains(&3306) {
        format!("mysql-db-{}", ip.split('.').last().unwrap_or("0"))
    } else if ports.contains(&5432) {
        format!("postgres-db-{}", ip.split('.').last().unwrap_or("0"))
    } else {
        format!("host-{}", ip.split('.').last().unwrap_or("0"))
    }
}

async fn capture_http_traffic(state: &AppState, duration: Duration) -> Result<Vec<HttpLog>> {
    let mut captured = Vec::new();

    // In demo mode, generate fake traffic
    if state.is_demo_mode {
        let start = Instant::now();
        use rand::seq::SliceRandom;
        use rand::Rng;
        use rand::SeedableRng;
        use rand::rngs::StdRng;

        let domains = vec![
            "api.example.com",
            "cdn.example.com",
            "auth.service.com",
        ];
        let paths = vec!["/api/users", "/api/auth", "/health", "/assets/app.js"];
        let methods = vec!["GET", "POST"];

        let mut rng = StdRng::from_entropy();
        
        while start.elapsed() < duration {
            tokio::time::sleep(Duration::from_millis(500)).await;
            
            let method = methods.choose(&mut rng).unwrap().to_string();
            let domain = domains.choose(&mut rng).unwrap().to_string();
            let path = paths.choose(&mut rng).unwrap().to_string();
            
            let log = HttpLog::new(
                method,
                path,
                if rng.gen_bool(0.9) { 200 } else { 500 },
                rng.gen_range(10..200),
                domain,
                0,
                rng.gen_range(100..5000),
            );
            
            state.add_log(log.clone()).await;
            captured.push(log);
        }
    } else {
        // In real mode, start the proxy and capture traffic
        info!("Starting HTTP proxy for traffic capture on port 8080");
        info!("Configure your browser/applications to use proxy: http://127.0.0.1:8080");
        
        let state_clone = Arc::clone(state);
        let proxy_handle = tokio::spawn(async move {
            if let Err(e) = crate::modules::http_proxy::start_proxy(state_clone).await {
                eprintln!("Proxy error: {}", e);
            }
        });

        // Let the proxy run for the specified duration
        tokio::time::sleep(duration).await;
        
        // Cancel the proxy task
        proxy_handle.abort();
        
        // Collect logs that were captured during the proxy run
        let logs = state.logs.read().await;
        captured = logs.iter().rev().take(100).cloned().collect::<Vec<_>>();
        drop(logs);
        
        info!("HTTP traffic capture completed: {} requests captured", captured.len());
    }

    Ok(captured)
}

fn generate_comprehensive_analysis(
    log_findings: &[LogFinding],
    devices: &[Device],
    http_logs: &[HttpLog],
) -> AnalysisResult {
    let mut risk_level = "low".to_string();
    let mut recommendations = Vec::new();

    // Analyze log findings
    let total_errors: u32 = log_findings.iter().filter(|f| f.severity == "ERROR").map(|f| f.count).sum();
    let total_warns: u32 = log_findings.iter().filter(|f| f.severity == "WARN").map(|f| f.count).sum();

    if total_errors > 100 {
        risk_level = "high".to_string();
        recommendations.push("Critical: System logs show high error rates. Investigate immediately.".to_string());
    } else if total_errors > 10 {
        risk_level = "medium".to_string();
        recommendations.push("Warning: Elevated error count in system logs. Review and fix issues.".to_string());
    }

    if total_warns > 50 {
        recommendations.push("Consider addressing warnings in logs to prevent future issues.".to_string());
    }

    // Analyze network
    let exposed_services: Vec<_> = devices.iter()
        .flat_map(|d| &d.open_ports)
        .filter(|p| **p == 22 || **p == 21 || **p == 3306 || **p == 5432)
        .collect();

    if !exposed_services.is_empty() {
        if risk_level == "low" {
            risk_level = "medium".to_string();
        }
        recommendations.push(format!("Network: {} potentially exposed services detected. Verify firewall rules.", exposed_services.len()));
    }

    // Analyze HTTP traffic
    let error_requests = http_logs.iter().filter(|l| l.is_error()).count();
    let slow_requests = http_logs.iter().filter(|l| l.is_slow()).count();

    if error_requests > http_logs.len() / 10 {
        if risk_level != "high" {
            risk_level = "medium".to_string();
        }
        recommendations.push(format!("HTTP: {:.1}% error rate detected in traffic analysis.", 
            (error_requests as f32 / http_logs.len().max(1) as f32) * 100.0));
    }

    if slow_requests > http_logs.len() / 5 {
        recommendations.push(format!("Performance: {:.1}% of requests are slow (>1000ms). Consider optimization.",
            (slow_requests as f32 / http_logs.len().max(1) as f32) * 100.0));
    }

    // Build summary
    let summary = format!(
        "System scan complete. Found {} log issues ({} errors, {} warnings), {} network devices, {} HTTP requests. Risk Level: {}",
        log_findings.len(),
        total_errors,
        total_warns,
        devices.len(),
        http_logs.len(),
        risk_level.to_uppercase()
    );

    if recommendations.is_empty() {
        recommendations.push("No significant issues found. System appears healthy.".to_string());
    }

    AnalysisResult {
        risk_level,
        summary,
        recommendations,
    }
}
