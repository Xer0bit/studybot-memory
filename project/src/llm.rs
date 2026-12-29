//! DeepSeek's own API, the model that writes the agent's actions, reviews and notes. Same endpoint and model as the dsx
//! harness. Key: DEEPSEEK_API_KEY in .env (DSX_API_KEY also works).
use serde_json::{json, Value};
use std::time::Duration;

const BASE: &str = "https://api.deepseek.com";
const MODEL: &str = "deepseek-flash";

pub fn key() -> Result<String, String> {
    std::env::var("DEEPSEEK_API_KEY")
        .or_else(|_| std::env::var("DSX_API_KEY"))
        .map_err(|_| "set DEEPSEEK_API_KEY in .env".into())
}

pub fn complete(system: &str, user: &str) -> Result<String, String> {
    complete_with(system, user, false)
}

/// Like `complete`, with the model's reasoning switched on: it works the problem through before it answers. Slower, and it
/// makes fewer careless mistakes. STUDYBOT_THINK=0 turns it off.
pub fn complete_think(system: &str, user: &str) -> Result<String, String> {
    complete_with(system, user, std::env::var("STUDYBOT_THINK").map(|v| v != "0").unwrap_or(true))
}

/// `complete_think`, waiting and retrying when DeepSeek answers "too many requests" (HTTP 429).
pub fn complete_think_retry(system: &str, user: &str) -> Result<String, String> {
    let mut wait = 10;
    for attempt in 0..4 {
        match complete_think(system, user) {
            Err(e) if e.contains("429") && attempt < 3 => {
                std::thread::sleep(Duration::from_secs(wait));
                wait *= 2;
            }
            other => return other,
        }
    }
    Err("deepseek: retries exhausted".into())
}

fn complete_with(system: &str, user: &str, think: bool) -> Result<String, String> {
    let key = key()?;
    let mode = if think { "enabled" } else { "disabled" };
    let body = json!({ "model": MODEL, "stream": false, "thinking": { "type": mode }, "messages": [
        { "role": "system", "content": system },
        { "role": "user", "content": user }
    ]});
    let reply: Value = ureq::post(&format!("{BASE}/chat/completions"))
        .set("Authorization", &format!("Bearer {key}"))
        .send_json(body)
        .map_err(|e| format!("deepseek: {e}"))?
        .into_json()
        .map_err(|e| e.to_string())?;
    reply["choices"][0]["message"]["content"]
        .as_str()
        .map(String::from)
        .ok_or_else(|| "deepseek: empty reply".to_string())
}

/// `complete`, waiting and retrying when DeepSeek answers "too many requests" (HTTP 429).
pub fn complete_retry(system: &str, user: &str) -> Result<String, String> {
    let mut wait = 10;
    for attempt in 0..4 {
        match complete(system, user) {
            Err(e) if e.contains("429") && attempt < 3 => {
                std::thread::sleep(Duration::from_secs(wait));
                wait *= 2;
            }
            other => return other,
        }
    }
    Err("deepseek: retries exhausted".into())
}

/// The model for writing and checking notes. DeepSeek by default. STUDYBOT_NOTES_PROVIDER=openrouter, with the OpenRouter key
/// and STUDYBOT_NOTES_MODEL (for example anthropic/claude-sonnet-5.5), sends these calls to a stronger model instead.
pub fn complete_notes(system: &str, user: &str) -> Result<String, String> {
    if std::env::var("STUDYBOT_NOTES_PROVIDER").map(|p| p == "openrouter").unwrap_or(false) {
        let key = std::env::var("OPEN_ROUTER_API").or_else(|_| std::env::var("OPENROUTER_API_KEY")).map_err(|_| "set OPEN_ROUTER_API in .env".to_string())?;
        let model = std::env::var("STUDYBOT_NOTES_MODEL").unwrap_or_else(|_| "anthropic/claude-sonnet-5.5".into());
        let body = json!({ "model": model, "messages": [{ "role": "system", "content": system }, { "role": "user", "content": user }] });
        let reply: Value = ureq::post("https://openrouter.ai/api/v1/chat/completions")
            .set("Authorization", &format!("Bearer {key}"))
            .send_json(body)
            .map_err(|e| format!("openrouter: {e}"))?
            .into_json()
            .map_err(|e| e.to_string())?;
        return reply["choices"][0]["message"]["content"].as_str().map(String::from).ok_or_else(|| "openrouter: empty reply".to_string());
    }
    complete_think_retry(system, user)
}
