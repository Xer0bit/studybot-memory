//! Jev native (TypeSafe's decision model, api.typesafe.ai). It answers yes/no questions with a probability for each,
//! so it is used to judge study material and assessments, not to write text. Key: JEV_API_KEY in .env.
//! The OpenRouter key (OPEN_ROUTER_API) is only used for the vector index's embeddings.
use serde_json::{json, Value};
use std::collections::HashMap;
use std::time::Duration;

const ENDPOINT: &str = "https://api.typesafe.ai/v1/systemone";

/// One yes/no question for Jev: its name, what to judge, and what "yes" and "no" mean.
pub struct Question<'a> {
    pub name: &'a str,
    pub ask: &'a str,
    pub yes: &'a str,
    pub no: &'a str,
}

pub fn native_key() -> Result<String, String> {
    std::env::var("JEV_API_KEY").map_err(|_| "set JEV_API_KEY in .env".into())
}

/// Probability (0 to 1) for each question, given the page or item as `state`.
pub fn native_ask(state: &Value, questions: &[Question]) -> Result<HashMap<String, f64>, String> {
    let key = native_key()?;
    let mut qs = serde_json::Map::new();
    for q in questions {
        qs.insert(q.name.to_string(), json!({ "type": "noul", "instructions": q.ask, "criteria": { "true": q.yes, "false": q.no } }));
    }
    let body = json!({ "model": "jev-latest", "state": state, "questions": qs });
    let agent = ureq::AgentBuilder::new().timeout(Duration::from_secs(30)).build();
    let reply: Value = agent
        .post(ENDPOINT)
        .set("Authorization", &format!("Bearer {key}"))
        .send_json(body)
        .map_err(|e| format!("jev native: {e}"))?
        .into_json()
        .map_err(|e| e.to_string())?;
    let mut out = HashMap::new();
    for q in questions {
        let p = reply["answers"][q.name]["noul"].as_f64().ok_or_else(|| format!("jev native gave no answer for {}", q.name))?;
        out.insert(q.name.to_string(), p);
    }
    Ok(out)
}

/// The OpenRouter key, used only for embeddings (vector index).
pub fn key() -> Result<String, String> {
    std::env::var("OPEN_ROUTER_API")
        .or_else(|_| std::env::var("OPENROUTER_API_KEY"))
        .map_err(|_| "set OPEN_ROUTER_API in .env".into())
}

/// The JSON object inside a reply, even when the model wraps it in prose or a code fence.
pub fn json_from(reply: &str) -> Result<Value, String> {
    let start = reply.find('{').ok_or("no JSON in reply")?;
    let end = reply.rfind('}').ok_or("no JSON in reply")?;
    serde_json::from_str(&reply[start..=end]).map_err(|e| format!("bad JSON: {e}"))
}
