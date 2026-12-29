use crate::App;
use anyhow::{Context, Result};
use serde_json::{json, Value};
use std::time::Duration;

pub async fn complete(app: &App, system: &str, user: &str) -> Result<String> {
    let body = json!({"model": app.cfg.model, "messages": [
        {"role": "system", "content": system}, {"role": "user", "content": user}]});
    let mut attempt = 1u32;
    loop {
        let sent = app.http
            .post("https://openrouter.ai/api/v1/chat/completions")
            .bearer_auth(&app.cfg.openrouter_key)
            .json(&body)
            .send().await
            .and_then(reqwest::Response::error_for_status);
        let result = match sent {
            Ok(r) => r.json::<Value>().await,
            Err(e) => Err(e),
        };
        match result {
            Ok(v) => {
                tracing::info!(model = %app.cfg.model, usage = %v["usage"], "llm call");
                let text = v["choices"][0]["message"]["content"].as_str()
                    .map(str::trim).filter(|t| !t.is_empty()).context("пустой ответ LLM")?;
                return Ok(text.chars().take(3500).collect());
            }
            Err(e) if attempt < 3 && e.status().is_none_or(|s| s == 429 || s.is_server_error()) => {
                tracing::warn!(attempt, "llm retry: {e}");
                tokio::time::sleep(Duration::from_secs(2u64.pow(attempt))).await;
                attempt += 1;
            }
            Err(e) => return Err(e.into()),
        }
    }
}
