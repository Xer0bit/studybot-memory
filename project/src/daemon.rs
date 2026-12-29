//! The background runner. It runs the agent again and again until the plan is complete. Between sessions it rests, and it
//! closes the automation browser at that rest point. It stops and alerts the student when it needs them: when the login
//! expires, when the agent asks a question, or when three sessions in a row make no progress. In those cases it leaves the
//! browser open for the student to take over.
use crate::{ff, harness, plan};
use std::collections::BTreeMap;
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::thread::sleep;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

const LOG: &str = "knowledge/alerts.log";
/// Rest between sessions, so the site is not used without a break.
const REST: Duration = Duration::from_secs(20 * 60);
/// Sessions in a row with no progress before the runner stops and asks for help.
const NO_PROGRESS_LIMIT: usize = 3;
/// Steps per session.
const SESSION_STEPS: usize = 400;

pub fn run(goal: &str, start_url: &str) -> Result<(), String> {
    let mut last = String::new();
    let mut same = 0usize;
    loop {
        let (reads, _) = harness::progress();
        if plan::complete(goal, &reads).0 {
            alert("All courses in the goal are complete.");
            return Ok(());
        }

        if let Err(e) = harness::run(goal, start_url, SESSION_STEPS) {
            alert(&format!("StudyBot stopped: {e}"));
            return Err(e);
        }

        if harness::paused() {
            // Nothing useful was due: rest and plan again, without counting it as stuck.
            ff::close_automation();
            sleep(REST);
            continue;
        }
        let (reads, waiting) = harness::progress();
        if plan::complete(goal, &reads).0 {
            alert("All courses in the goal are complete.");
            return Ok(());
        }
        if !waiting.is_empty() {
            alert(&format!("StudyBot needs you: {waiting}"));
            return Ok(());
        }
        let sig = goal_signature(goal, &reads);
        if sig == last {
            same += 1;
        } else {
            same = 0;
            last = sig;
        }
        if same >= NO_PROGRESS_LIMIT {
            alert("StudyBot made no progress in three sessions. Check the browser window.");
            return Ok(());
        }

        // A normal rest: close the automation browser, so the next session can start cleanly.
        ff::close_automation();
        sleep(REST);
    }
}

fn goal_signature(goal: &str, reads: &BTreeMap<String, usize>) -> String {
    plan::goal_courses(goal).iter().map(|c| plan::signature(c, reads)).collect::<Vec<_>>().join(";")
}

/// A desktop notification plus a line in knowledge/alerts.log, so an alert is never missed silently.
fn alert(message: &str) {
    let stamp = SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
    let _ = fs::create_dir_all("knowledge");
    if let Ok(mut f) = OpenOptions::new().create(true).append(true).open(LOG) {
        let _ = writeln!(f, "{stamp} {message}");
    }
    crate::notify::desktop(message);
    crate::notify::push(message);
    println!("ALERT: {message}");
}
