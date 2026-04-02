use crate::app::AppState;
use crate::core::models::Insight;
use anyhow::Result;
use serde_json::{json, Value};
use std::collections::HashMap;
use std::sync::Arc;
use tracing::info;

pub async fn analyze(state: Arc<AppState>) -> Result<()> {
    let logs = state.logs.read().await;
    let logs_analyzed = logs.len();

    if logs_analyzed == 0 {
        info!("No logs to analyze");
        let insight = Insight::new(
            "low".to_string(),
            "No HTTP logs captured".to_string(),
            "Start the proxy to capture traffic".to_string(),
            0,
        );
        state.set_insight(insight).await;
        return Ok(());
    }

    // Analyze logs
    let mut error_count = 0;
    let mut slow_count = 0;
    let mut domains: HashMap<String, u32> = HashMap::new();

    for log in logs.iter() {
        if log.is_error() {
            error_count += 1;
        }
        if log.is_slow() {
            slow_count += 1;
        }
        *domains.entry(log.domain.clone()).or_insert(0) += 1;
    }

    // Build analysis prompt
    let analysis = format!(
        "HTTP Traffic Analysis:\n\
         Total requests: {}\n\
         Error rate: {:.1}%\n\
         Slow requests (>1000ms): {}\n\
         Top domains: {:?}",
        logs_analyzed,
        (error_count as f32 / logs_analyzed as f32) * 100.0,
        slow_count,
        domains.iter().take(5).collect::<Vec<_>>()
    );

    info!("Analysis summary: {}", analysis);

    // Check if we have API key for real Gemini call
    let config = state.config.read().await;
    let has_api_key = config.gemini_api_key.is_some();
    drop(config);

    let insight = if has_api_key && !state.is_demo_mode {
        call_gemini(state.clone(), &analysis, logs_analyzed).await.unwrap_or_else(|e| {
            info!("Gemini call failed, using fallback: {}", e);
            generate_fallback_insight(&analysis, logs_analyzed)
        })
    } else {
        generate_fallback_insight(&analysis, logs_analyzed)
    };

    state.set_insight(insight).await;
    Ok(())
}

async fn call_gemini(
    state: Arc<AppState>,
    analysis: &str,
    logs_analyzed: usize,
) -> Result<Insight> {
    let config = state.config.read().await;
    let api_key = config
        .gemini_api_key
        .as_ref()
        .ok_or_else(|| anyhow::anyhow!("No API key"))?
        .clone();
    drop(config);

    let url = format!(
        "https://generativelanguage.googleapis.com/v1beta/models/gemini-1.5-flash:generateContent?key={}",
        api_key
    );

    let prompt = format!(
        "Analyze this HTTP traffic for security issues. Return ONLY valid JSON with fields: risk (low|medium|high), reason (brief), recommendation (brief).\n\n{}",
        analysis
    );

    let body = json!({
        "contents": [{
            "parts": [{ "text": prompt }]
        }]
    });

    let client = reqwest::Client::new();
    let response = client.post(&url).json(&body).send().await?;

    let json: Value = response.json().await?;

    // Parse response
    if let Some(candidates) = json.get("candidates").and_then(|c| c.as_array()) {
        if let Some(candidate) = candidates.first() {
            if let Some(content) = candidate.get("content") {
                if let Some(parts) = content.get("parts").and_then(|p| p.as_array()) {
                    if let Some(part) = parts.first() {
                        if let Some(text) = part.get("text").and_then(|t| t.as_str()) {
                            // Extract JSON from text
                            if let Ok(insight_json) = serde_json::from_str::<Value>(text) {
                                let risk = insight_json
                                    .get("risk")
                                    .and_then(|r| r.as_str())
                                    .unwrap_or("medium")
                                    .to_string();
                                let reason = insight_json
                                    .get("reason")
                                    .and_then(|r| r.as_str())
                                    .unwrap_or("Analysis complete")
                                    .to_string();
                                let recommendation = insight_json
                                    .get("recommendation")
                                    .and_then(|r| r.as_str())
                                    .unwrap_or("Review logs for details")
                                    .to_string();

                                return Ok(Insight::new(risk, reason, recommendation, logs_analyzed));
                            }
                        }
                    }
                }
            }
        }
    }

    anyhow::bail!("Failed to parse Gemini response")
}

fn generate_fallback_insight(_analysis: &str, logs_analyzed: usize) -> Insight {
    let risk = if logs_analyzed > 100 { "medium" } else { "low" };
    let reason = format!(
        "Analyzed {} HTTP requests. {}",
        logs_analyzed,
        if logs_analyzed > 100 {
            "Significant traffic detected."
        } else {
            "Low traffic volume."
        }
    );
    let recommendation = "Review the HTTP logs for detailed analysis. Look for patterns in error responses and slow requests.".to_string();

    Insight::new(risk.to_string(), reason, recommendation, logs_analyzed)
}
