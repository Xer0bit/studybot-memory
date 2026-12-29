//! Run trace: one JSON line per event in knowledge/logs/run-<stamp>.jsonl. Each run leaves a full record of what the
//! agent saw, what the model answered, what it did and what came back, so the next run can be reviewed and improved.
use serde_json::{json, Value};
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::PathBuf;
use std::sync::Mutex;
use std::time::{SystemTime, UNIX_EPOCH};

const DIR: &str = "knowledge/logs";
/// Long texts (model replies, page text) are cut to this many characters in the trace.
const MAX: usize = 4000;

static FILE: Mutex<Option<PathBuf>> = Mutex::new(None);

/// Starts a new trace file for this run.
pub fn start(run: &str) {
    let _ = fs::create_dir_all(DIR);
    let path = PathBuf::from(DIR).join(format!("run-{run}.jsonl"));
    *FILE.lock().unwrap_or_else(|e| e.into_inner()) = Some(path);
    event("run_start", json!({ "run": run }));
}

/// Appends one event to the current run's trace. Does nothing before `start`.
pub fn event(kind: &str, data: Value) {
    let guard = FILE.lock().unwrap_or_else(|e| e.into_inner());
    let Some(path) = guard.as_ref() else { return };
    let t = SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs_f64()).unwrap_or(0.0);
    let line = json!({ "t": t, "kind": kind, "data": data }).to_string();
    if let Ok(mut f) = OpenOptions::new().create(true).append(true).open(path) {
        let _ = writeln!(f, "{line}");
    }
}

/// A text cut to the trace limit, so one huge page cannot fill the file.
pub fn cut(text: &str) -> String {
    text.chars().take(MAX).collect()
}
