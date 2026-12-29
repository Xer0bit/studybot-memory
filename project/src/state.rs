//! Durable task queue. Every change is written to state.json before the next step starts, so a crash or reboot
//! loses at most the step that was running, and that step is retried on the next start.
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::Path;

pub const STATE_FILE: &str = "state.json";
const MAX_ATTEMPTS: u32 = 3;

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum Status {
    Pending,
    Running,
    Done,
    Failed,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Task {
    pub id: u64,
    pub kind: String, // syllabus | transcribe | notes
    pub arg: String,
    pub status: Status,
    pub attempts: u32,
    pub error: Option<String>,
}

#[derive(Serialize, Deserialize, Default, Debug)]
pub struct State {
    pub next_id: u64,
    pub queue: Vec<Task>,
}

impl State {
    /// Load state, or start empty. A task left as Running means the last run stopped mid-step: make it pending again.
    pub fn load(path: &Path) -> Result<State, String> {
        let mut s: State = match fs::read_to_string(path) {
            Ok(t) => serde_json::from_str(&t).map_err(|e| format!("{}: {e}", path.display()))?,
            Err(_) => State::default(),
        };
        for t in s.queue.iter_mut().filter(|t| t.status == Status::Running) {
            t.status = Status::Pending;
        }
        Ok(s)
    }

    /// Atomic save: write a temp file, then rename over the old one.
    pub fn save(&self, path: &Path) -> Result<(), String> {
        let body = serde_json::to_vec_pretty(self).map_err(|e| e.to_string())?;
        dsx::config::write_atomic(path, &body).map_err(|e| format!("{}: {e}", path.display()))
    }

    pub fn enqueue(&mut self, kind: &str, arg: &str) -> u64 {
        self.next_id += 1;
        let id = self.next_id;
        self.queue.push(Task { id, kind: kind.into(), arg: arg.into(), status: Status::Pending, attempts: 0, error: None });
        id
    }

    /// Next pending task, marked Running. Returns a copy, so the caller can run it without holding `self`.
    pub fn take(&mut self) -> Option<Task> {
        let t = self.queue.iter_mut().find(|t| t.status == Status::Pending)?;
        t.status = Status::Running;
        t.attempts += 1;
        Some(t.clone())
    }

    /// Record the outcome. A failed task goes back to Pending until it has used up its attempts.
    pub fn finish(&mut self, id: u64, result: Result<(), String>) {
        if let Some(t) = self.queue.iter_mut().find(|t| t.id == id) {
            match result {
                Ok(()) => {
                    t.status = Status::Done;
                    t.error = None;
                }
                Err(e) => {
                    t.error = Some(e);
                    t.status = if t.attempts >= MAX_ATTEMPTS { Status::Failed } else { Status::Pending };
                }
            }
        }
    }

    pub fn counts(&self) -> (usize, usize, usize) {
        let c = |s: Status| self.queue.iter().filter(|t| t.status == s).count();
        (c(Status::Pending), c(Status::Done), c(Status::Failed))
    }
}
