//! The action ledger: one line per action the agent took, with its course, target, result and who chose it. The planner
//! reads the recent lines before each session, so the agent can see what it has been doing and learn from it.
use serde_json::{json, Value};
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

const FILE: &str = "knowledge/logs/ledger.jsonl";

/// Appends one action outcome to the ledger.
pub fn record(mut entry: Value) {
    let t = SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
    entry["t"] = json!(t);
    if let Some(dir) = Path::new(FILE).parent() {
        let _ = fs::create_dir_all(dir);
    }
    if let Ok(mut f) = OpenOptions::new().create(true).append(true).open(FILE) {
        let _ = writeln!(f, "{entry}");
    }
}

/// The last `n` ledger entries, oldest first.
pub fn recent(n: usize) -> Vec<Value> {
    let text = fs::read_to_string(FILE).unwrap_or_default();
    let lines: Vec<&str> = text.lines().collect();
    lines[lines.len().saturating_sub(n)..].iter().filter_map(|l| serde_json::from_str(l).ok()).collect()
}
