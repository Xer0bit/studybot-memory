//! The agent's memory of what it has learned. Lessons come from two places: events the harness sees (a repeated action,
//! a rejected quote, an empty page) and a short review by Jev at the end of each run. The most repeated lessons are
//! shown to Jev in every prompt, so the agent improves run after run.
use crate::jev;
use crate::llm;
use serde::{Deserialize, Serialize};
use serde_json::json;
use std::fs;
use std::path::Path;

const FILE: &str = "knowledge/memory/lessons.json";
/// How many lessons are shown to Jev in each prompt.
const SHOW: usize = 30;
const MAX_TEXT: usize = 300;

#[derive(Serialize, Deserialize, Clone)]
pub struct Lesson {
    pub text: String,
    pub count: u32,
    pub last_run: String,
}

fn load() -> Vec<Lesson> {
    fs::read_to_string(FILE).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default()
}

fn save(lessons: &[Lesson]) -> Result<(), String> {
    if let Some(dir) = Path::new(FILE).parent() {
        fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    }
    let body = serde_json::to_vec_pretty(lessons).map_err(|e| e.to_string())?;
    fs::write(FILE, body).map_err(|e| format!("{FILE}: {e}"))
}

/// Adds a lesson. A lesson already known gets its count raised instead of a copy being added.
pub fn add(text: &str, run: &str) -> Result<(), String> {
    let text: String = text.trim().chars().take(MAX_TEXT).collect();
    if text.is_empty() {
        return Ok(());
    }
    let mut all = load();
    match all.iter_mut().find(|l| l.text.eq_ignore_ascii_case(&text)) {
        Some(l) => {
            l.count += 1;
            l.last_run = run.to_string();
        }
        None => all.push(Lesson { text, count: 1, last_run: run.to_string() }),
    }
    save(&all)
}

/// The lessons shown in every prompt: the most repeated first.
pub fn top() -> Vec<String> {
    let mut all = load();
    all.sort_by(|a, b| b.count.cmp(&a.count));
    // Only a lesson confirmed again and again (by events the code saw) is shown. A lesson a model wrote after one run, and
    // nobody checked, is an opinion: it is kept out of the prompt.
    all.into_iter().filter(|l| l.count >= 3).take(SHOW).map(|l| l.text).collect()
}

/// At the end of a run, Jev reviews the run's actions and proposes lessons. They join the memory like any other lesson.
/// Returns how many lessons were proposed.
pub fn reflect(run: &str, history: &[String], stop_reason: &str) -> Result<usize, String> {
    if history.is_empty() {
        return Ok(0);
    }
    let system = "You review one run of a study agent on a university course website. Reply with only JSON: \
        {\"lessons\": [\"...\"]}. Give at most 5 lessons. Each lesson is one short, specific, actionable rule for \
        navigating this site, or for studying the material better next time. Name the control or situation that caused \
        the problem. Do not state course facts. If nothing useful happened, return an empty list.";
    let user = json!({ "stop_reason": stop_reason, "known_lessons": top(), "run_history": history }).to_string();
    let reply = llm::complete_retry(system, &user)?;
    let v = jev::json_from(&reply)?;
    let mut n = 0;
    for lesson in v["lessons"].as_array().cloned().unwrap_or_default() {
        if let Some(text) = lesson.as_str() {
            add(text, run)?;
            n += 1;
        }
    }
    Ok(n)
}
