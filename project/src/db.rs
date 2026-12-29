//! StudyBot's own database (knowledge/studybot.db): the record of which lectures are covered, which notes exist, what the
//! portal marks as started or done, and how far each course has got. The prompt and the log files are never the record.
use crate::plan;
use rusqlite::{params, Connection};
use std::collections::{BTreeMap, HashSet};
use std::fs;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

const FILE: &str = "knowledge/studybot.db";
/// The first version of the covered-lectures record. It is moved into the database once.
const OLD_LECTURES: &str = "knowledge/lectures.json";

fn now() -> i64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs() as i64).unwrap_or(0)
}

fn err(e: rusqlite::Error) -> String {
    format!("{FILE}: {e}")
}

fn schema(c: &Connection) -> Result<(), String> {
    c.execute_batch(
        "CREATE TABLE IF NOT EXISTS lectures(key TEXT PRIMARY KEY, course TEXT NOT NULL, title TEXT NOT NULL DEFAULT '', covered_by TEXT NOT NULL, at INTEGER NOT NULL);
         CREATE TABLE IF NOT EXISTS notes(path TEXT PRIMARY KEY, course TEXT NOT NULL, title TEXT NOT NULL, quote TEXT NOT NULL DEFAULT '', body TEXT NOT NULL, at INTEGER NOT NULL);
         CREATE TABLE IF NOT EXISTS items(course TEXT NOT NULL, href TEXT NOT NULL, title TEXT NOT NULL, status TEXT NOT NULL DEFAULT '', visited INTEGER NOT NULL DEFAULT 0, PRIMARY KEY(course, title));
         CREATE TABLE IF NOT EXISTS text_notes(course TEXT NOT NULL, text TEXT NOT NULL, notes INTEGER NOT NULL, at INTEGER NOT NULL, PRIMARY KEY(course, text));
         CREATE TABLE IF NOT EXISTS item_texts(course TEXT NOT NULL, title TEXT NOT NULL, href TEXT NOT NULL, text TEXT NOT NULL, PRIMARY KEY(course, title, text));
         CREATE TABLE IF NOT EXISTS item_reviewed(course TEXT NOT NULL, title TEXT NOT NULL, PRIMARY KEY(course, title));
         CREATE TABLE IF NOT EXISTS outcomes(at INTEGER NOT NULL, kind TEXT NOT NULL, situation TEXT NOT NULL, action TEXT NOT NULL, ok INTEGER NOT NULL, detail TEXT NOT NULL DEFAULT '');
         CREATE TABLE IF NOT EXISTS course_pages(course TEXT PRIMARY KEY, outline TEXT NOT NULL);
         CREATE TABLE IF NOT EXISTS course_stage(course TEXT NOT NULL, stage TEXT NOT NULL, status TEXT NOT NULL, next TEXT NOT NULL DEFAULT '', at INTEGER NOT NULL, PRIMARY KEY(course, stage));",
    )
    .map_err(err)
}

/// Opens the database, creating it on first use. Several processes (the agent, the window, the command line) may use it at
/// once, so a busy database is waited for.
pub fn open() -> Result<Connection, String> {
    fs::create_dir_all("knowledge").map_err(|e| e.to_string())?;
    let c = Connection::open(FILE).map_err(err)?;
    c.busy_timeout(Duration::from_secs(5)).map_err(err)?;
    schema(&c)?;
    import_old_lectures(&c);
    Ok(c)
}

fn import_old_lectures(c: &Connection) {
    let Ok(text) = fs::read_to_string(OLD_LECTURES) else { return };
    let Ok(v) = serde_json::from_str::<serde_json::Value>(&text) else { return };
    for (key, e) in v.as_object().into_iter().flatten() {
        let _ = c.execute(
            "INSERT OR IGNORE INTO lectures(key, course, title, covered_by, at) VALUES (?1, ?2, ?3, ?4, ?5)",
            params![key, e["course"].as_str().unwrap_or(""), e["title"].as_str().unwrap_or(""), e["by"].as_str().unwrap_or("transcribed"), now()],
        );
    }
    let _ = fs::rename(OLD_LECTURES, "knowledge/lectures.json.imported");
}

// ---- lectures ----

/// Who covered the lecture. A lecture only listed from the gallery ("pending") is not covered yet.
pub fn lecture_by(key: &str) -> Option<String> {
    open().ok()?.query_row("SELECT covered_by FROM lectures WHERE key = ?1 AND covered_by != 'pending'", [key], |r| r.get(0)).ok()
}

pub fn lecture_ids() -> Vec<String> {
    let Ok(c) = open() else { return Vec::new() };
    let Ok(mut q) = c.prepare("SELECT key FROM lectures WHERE covered_by != 'pending'") else { return Vec::new() };
    q.query_map([], |r| r.get(0)).map(|rows| rows.flatten().collect()).unwrap_or_default()
}

pub fn lecture_mark(key: &str, course: &str, title: &str, by: &str) -> Result<(), String> {
    open()?
        .execute(
            "INSERT INTO lectures(key, course, title, covered_by, at) VALUES (?1, ?2, ?3, ?4, ?5)
             ON CONFLICT(key) DO UPDATE SET course = excluded.course, covered_by = excluded.covered_by, at = excluded.at,
               title = CASE WHEN excluded.title = '' THEN lectures.title ELSE excluded.title END",
            params![key, course, title, by, now()],
        )
        .map(|_| ())
        .map_err(err)
}

/// A recording seen in a course's gallery. It stays pending until it is played, and an existing record is left alone.
pub fn lecture_seen(key: &str, course: &str, title: &str) {
    if key.is_empty() {
        return;
    }
    let Ok(c) = open() else { return };
    let _ = c.execute("INSERT OR IGNORE INTO lectures(key, course, title, covered_by, at) VALUES (?1, ?2, ?3, 'pending', ?4)", params![key, course, title, now()]);
    let _ = c.execute("UPDATE lectures SET title = ?2 WHERE key = ?1 AND covered_by = 'pending' AND ?2 != ''", params![key, title]);
}

/// Lectures of a course that are covered, and that are still to play.
pub fn lecture_counts(course: &str) -> (i64, i64) {
    let Ok(c) = open() else { return (0, 0) };
    let n = |sql: &str| c.query_row(sql, [course], |r| r.get(0)).unwrap_or(0);
    (
        n("SELECT COUNT(*) FROM lectures WHERE course = ?1 AND covered_by != 'pending'"),
        n("SELECT COUNT(*) FROM lectures WHERE course = ?1 AND covered_by = 'pending'"),
    )
}

/// Titles of the lectures of a course that are still to play.
pub fn lecture_pending(course: &str) -> Vec<String> {
    let Ok(c) = open() else { return Vec::new() };
    let Ok(mut q) = c.prepare("SELECT title FROM lectures WHERE course = ?1 AND covered_by = 'pending' ORDER BY title") else { return Vec::new() };
    q.query_map([course], |r| r.get(0)).map(|rows| rows.flatten().collect()).unwrap_or_default()
}

/// The course's own outline page address. Only the sync writes it, from the page it opened by the course's title.
pub fn course_outline(course: &str) -> Option<String> {
    open().ok()?.query_row("SELECT outline FROM course_pages WHERE course = ?1", [course], |r| r.get(0)).ok()
}

/// Every goal course with its outline page address.
pub fn course_outlines() -> Vec<(String, String)> {
    let Ok(c) = open() else { return Vec::new() };
    let Ok(mut q) = c.prepare("SELECT course, outline FROM course_pages") else { return Vec::new() };
    q.query_map([], |r| Ok((r.get(0)?, r.get(1)?))).map(|rows| rows.flatten().collect()).unwrap_or_default()
}

pub fn set_outline(course: &str, url: &str) {
    if let Ok(c) = open() {
        let _ = c.execute("INSERT INTO course_pages(course, outline) VALUES (?1, ?2) ON CONFLICT(course) DO UPDATE SET outline = excluded.outline", params![course, url]);
    }
}

/// How many lectures of a course came from its Kaltura gallery (entry ids such as "1_56yr6s38"), as opposed to a document.
pub fn kaltura_lectures(course: &str) -> i64 {
    open()
        .and_then(|c| c.query_row("SELECT COUNT(*) FROM lectures WHERE course = ?1 AND length(key) = 10 AND key GLOB '[0-9]_*'", [course], |r| r.get(0)).map_err(err))
        .unwrap_or(0)
}

pub fn lecture_list() -> Vec<String> {
    let Ok(c) = open() else { return Vec::new() };
    let Ok(mut q) = c.prepare("SELECT covered_by, course, title, key FROM lectures ORDER BY course, title") else { return Vec::new() };
    q.query_map([], |r| Ok(format!("{:<12} {} - {} ({})", r.get::<_, String>(0)?, r.get::<_, String>(1)?, r.get::<_, String>(2)?, r.get::<_, String>(3)?)))
        .map(|rows| rows.flatten().collect())
        .unwrap_or_default()
}

// ---- notes ----

/// Words that identify a note's topic: four letters or more, and numbers (so "step 1" and "step 2" differ).
fn words(s: &str) -> HashSet<String> {
    s.to_lowercase()
        .split(|c: char| !c.is_alphanumeric())
        .filter(|w| w.chars().count() >= 4 || (!w.is_empty() && w.chars().all(|c| c.is_ascii_digit())))
        .map(String::from)
        .collect()
}

fn jaccard(a: &HashSet<String>, b: &HashSet<String>) -> f64 {
    if a.is_empty() || b.is_empty() {
        return 0.0;
    }
    a.intersection(b).count() as f64 / a.union(b).count() as f64
}

/// The earlier note of this course that a new one repeats: the same quote, mostly the same words, or a similar title with
/// overlapping content. Returns its title and path.
fn similar_in(c: &Connection, course: &str, title: &str, quote: &str, markdown: &str) -> Option<(String, String)> {
    let (new_title, new_body) = (words(title), words(markdown));
    let mut q = c.prepare("SELECT title, path, quote, body FROM notes WHERE course = ?1").ok()?;
    let rows = q.query_map([course], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?, r.get::<_, String>(2)?, r.get::<_, String>(3)?))).ok()?;
    for (t, path, old_quote, body) in rows.flatten() {
        let body_sim = jaccard(&new_body, &words(&body));
        let same_quote = !quote.is_empty() && quote == old_quote;
        if same_quote || body_sim >= 0.5 || (jaccard(&new_title, &words(&t)) >= 0.6 && body_sim >= 0.3) {
            return Some((t, path));
        }
    }
    None
}

pub fn similar_note(course: &str, title: &str, quote: &str, markdown: &str) -> Option<(String, String)> {
    similar_in(&open().ok()?, course, title, quote, markdown)
}

pub fn note_add(course: &str, title: &str, path: &str, quote: &str, body: &str) -> Result<(), String> {
    open()?
        .execute(
            "INSERT OR REPLACE INTO notes(path, course, title, quote, body, at) VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            params![path, course, title, quote, body, now()],
        )
        .map(|_| ())
        .map_err(err)
}

/// Brings notes already on disk into the database, so the duplicate check knows about them.
pub fn sync_notes(courses: &[String]) {
    let Ok(c) = open() else { return };
    for course in courses {
        let Ok(rd) = fs::read_dir(plan::course_folder(course).join("notes")) else { continue };
        for e in rd.flatten() {
            let path = e.path();
            let Ok(body) = fs::read_to_string(&path) else { continue };
            let title = body.lines().next().unwrap_or("").trim_start_matches('#').trim().to_string();
            let quote = body.lines().find_map(|l| l.strip_prefix("> ")).unwrap_or("").to_string();
            let _ = c.execute(
                "INSERT OR IGNORE INTO notes(path, course, title, quote, body, at) VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
                params![path.to_string_lossy(), course, title, quote, body, now()],
            );
        }
    }
}

/// A text name without its ".txt", the way the plan names it.
fn text_key(text: &str) -> &str {
    text.strip_suffix(".txt").unwrap_or(text)
}

/// Records that the notes for a saved text have been written (or that it holds nothing to note), and how many there are.
pub fn text_mark(course: &str, text: &str, notes: usize) {
    if let Ok(c) = open() {
        let _ = c.execute(
            "INSERT OR REPLACE INTO text_notes(course, text, notes, at) VALUES (?1, ?2, ?3, ?4)",
            params![course, text_key(text), notes as i64, now()],
        );
    }
}

/// The saved texts of a course that the note pipeline has already processed.
pub fn texts_done(course: &str) -> HashSet<String> {
    let Ok(c) = open() else { return HashSet::new() };
    let Ok(mut q) = c.prepare("SELECT text FROM text_notes WHERE course = ?1") else { return HashSet::new() };
    q.query_map([course], |r| r.get(0)).map(|rows| rows.flatten().collect()).unwrap_or_default()
}

/// The saved texts that gave at least one note. A text that gave none (a menu, a blank page) taught nothing.
pub fn texts_with_notes(course: &str) -> HashSet<String> {
    let Ok(c) = open() else { return HashSet::new() };
    let Ok(mut q) = c.prepare("SELECT text FROM text_notes WHERE course = ?1 AND notes > 0") else { return HashSet::new() };
    q.query_map([course], |r| r.get(0)).map(|rows| rows.flatten().collect()).unwrap_or_default()
}

/// Records that the bot opened an item and read what is on it.
pub fn reviewed_add(course: &str, title: &str) {
    if let Ok(c) = open() {
        let _ = c.execute("INSERT OR IGNORE INTO item_reviewed(course, title) VALUES (?1, ?2)", params![course, title]);
    }
}

pub fn reviewed(course: &str) -> HashSet<String> {
    let Ok(c) = open() else { return HashSet::new() };
    let Ok(mut q) = c.prepare("SELECT title FROM item_reviewed WHERE course = ?1") else { return HashSet::new() };
    q.query_map([course], |r| r.get(0)).map(|rows| rows.flatten().collect()).unwrap_or_default()
}

// ---- learning: what really worked, counted ----

fn outcome_in(c: &Connection, kind: &str, situation: &str, action: &str, ok: bool, detail: &str) {
    let detail: String = detail.chars().take(200).collect();
    let _ = c.execute("INSERT INTO outcomes(at, kind, situation, action, ok, detail) VALUES (?1, ?2, ?3, ?4, ?5, ?6)", params![now(), kind, situation, action, ok as i64, detail]);
}

/// Records the result of something the agent did, judged by code (a tick confirmed, a file saved, the page changed), never by
/// a model's opinion. This is what the agent learns from.
pub fn outcome(kind: &str, situation: &str, action: &str, ok: bool, detail: &str) {
    if let Ok(c) = open() {
        outcome_in(&c, kind, situation, action, ok, detail);
    }
}

fn track_in(c: &Connection, kind: &str, situation: &str, action: &str) -> (i64, i64) {
    c.query_row(
        "SELECT COALESCE(SUM(ok), 0), COUNT(*) FROM outcomes WHERE kind = ?1 AND situation = ?2 AND action = ?3",
        params![kind, situation, action],
        |r| Ok((r.get(0)?, r.get(1)?)),
    )
    .unwrap_or((0, 0))
}

/// How often an action worked in a situation: (successes, tries).
pub fn track_record(kind: &str, situation: &str, action: &str) -> (i64, i64) {
    open().map(|c| track_in(&c, kind, situation, action)).unwrap_or((0, 0))
}

fn playbook_in(c: &Connection) -> Vec<(String, String, String, i64, i64)> {
    let Ok(mut q) = c.prepare("SELECT kind, situation, action, SUM(ok), COUNT(*) FROM outcomes GROUP BY kind, situation, action ORDER BY COUNT(*) DESC, kind, action") else { return Vec::new() };
    q.query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?))).map(|rows| rows.flatten().collect()).unwrap_or_default()
}

/// Everything the agent has tried, with how often it worked: (kind, situation, action, successes, tries).
pub fn playbook() -> Vec<(String, String, String, i64, i64)> {
    open().map(|c| playbook_in(&c)).unwrap_or_default()
}

pub fn outcome_count() -> i64 {
    open().and_then(|c| c.query_row("SELECT COUNT(*) FROM outcomes", [], |r| r.get(0)).map_err(err)).unwrap_or(0)
}

/// Starts the evidence from what the old action ledger already shows: notes saved or rejected, lectures played or not.
pub fn backfill_from_ledger() {
    let Ok(c) = open() else { return };
    if outcome_count() > 0 {
        return;
    }
    let Ok(text) = fs::read_to_string("knowledge/logs/ledger.jsonl") else { return };
    for line in text.lines() {
        let Ok(v) = serde_json::from_str::<serde_json::Value>(line) else { continue };
        let result = v["result"].as_str().unwrap_or("");
        match v["action"].as_str().unwrap_or("") {
            "save_note" => outcome_in(&c, "model_action", "other", "save_note", result.starts_with("Note saved"), "ledger"),
            "video" => outcome_in(&c, "video", "gallery", "play+transcribe", result.starts_with("Played") || result.contains("Saved to the course folder"), "ledger"),
            _ => {}
        }
    }
}

/// Titles of the notes a course already has.
pub fn note_titles(course: &str) -> Vec<String> {
    let Ok(c) = open() else { return Vec::new() };
    let Ok(mut q) = c.prepare("SELECT title FROM notes WHERE course = ?1 ORDER BY at") else { return Vec::new() };
    q.query_map([course], |r| r.get(0)).map(|rows| rows.flatten().collect()).unwrap_or_default()
}

/// Records that a saved text came from a portal item (the item whose page the file was downloaded on), so the item can be
/// ticked once its text is processed even when the file is named differently ("IST_Les3" gives "3-Traffic Detectors(1).pptx").
pub fn item_text_add(course: &str, title: &str, href: &str, text: &str) {
    if let Ok(c) = open() {
        let _ = c.execute("INSERT OR IGNORE INTO item_texts(course, title, href, text) VALUES (?1, ?2, ?3, ?4)", params![course, title, href, text_key(text)]);
    }
}

/// The saved texts that came from a portal item.
pub fn item_texts(course: &str, title: &str) -> Vec<String> {
    let Ok(c) = open() else { return Vec::new() };
    let Ok(mut q) = c.prepare("SELECT text FROM item_texts WHERE course = ?1 AND title = ?2") else { return Vec::new() };
    q.query_map(params![course, title], |r| r.get(0)).map(|rows| rows.flatten().collect()).unwrap_or_default()
}

/// Portal items of a course not ticked yet: title and the page to open to tick them.
pub fn open_items(course: &str) -> Vec<(String, String)> {
    let Ok(c) = open() else { return Vec::new() };
    let Ok(mut q) = c.prepare("SELECT title, href FROM items WHERE course = ?1 AND status != 'Completed' AND href != '' ORDER BY title") else { return Vec::new() };
    q.query_map([course], |r| Ok((r.get(0)?, r.get(1)?))).map(|rows| rows.flatten().collect()).unwrap_or_default()
}

// ---- progress ----

/// The portal's own progress mark for one content item.
pub fn item(course: &str, href: &str, title: &str, status: &str, visited: bool) {
    let Ok(c) = open() else { return };
    let _ = c.execute(
        "INSERT INTO items(course, href, title, status, visited) VALUES (?1, ?2, ?3, ?4, ?5)
         ON CONFLICT(course, title) DO UPDATE SET href = excluded.href, status = excluded.status, visited = excluded.visited",
        params![course, href, title, status, visited as i32],
    );
}

/// Records where every goal course stands (each stage done, todo or failed), so progress can be read from the database.
pub fn snapshot(courses: &[String], reads: &BTreeMap<String, usize>) {
    let Ok(c) = open() else { return };
    for course in courses {
        for s in plan::stages(course, reads) {
            let _ = c.execute(
                "INSERT INTO course_stage(course, stage, status, next, at) VALUES (?1, ?2, ?3, ?4, ?5)
                 ON CONFLICT(course, stage) DO UPDATE SET status = excluded.status, next = excluded.next, at = excluded.at",
                params![course, s.name, s.status, s.next, now()],
            );
        }
    }
}

/// One block per course. A course is covered only when every item (assessments aside) is ticked as done in Blackboard; the
/// block says how many are ticked and which are left, and why.
pub fn report(courses: &[String]) -> Result<String, String> {
    let c = open()?;
    let reads = crate::harness::progress().0;
    let count = |sql: &str, course: &str| -> i64 { c.query_row(sql, [course], |r| r.get(0)).unwrap_or(0) };
    let mut out = String::new();
    for course in courses {
        let mut q = c.prepare("SELECT title, status FROM items WHERE course = ?1 ORDER BY title").map_err(err)?;
        let rows: Vec<(String, String)> = q.query_map([course], |r| Ok((r.get(0)?, r.get(1)?))).map_err(err)?.flatten().collect();
        let (mut ticked, mut assessments, mut left) = (0, 0, Vec::new());
        for (title, status) in &rows {
            let state = crate::plan::item_state(course, title, &reads);
            if status == "Completed" {
                ticked += 1;
            } else if state == "assessment" {
                assessments += 1;
            } else {
                left.push(format!("{title} ({state})"));
            }
        }
        let verdict = if rows.is_empty() {
            "NOT READ YET (run `studybot sync`)".to_string()
        } else if left.is_empty() {
            "COVERED".to_string()
        } else {
            format!("NOT COVERED: {} item(s) left", left.len())
        };
        out.push_str(&format!("== {course}: {verdict}\n"));
        out.push_str(&format!("   items:    {} found, {ticked} ticked, {assessments} assessment(s) never touched, {} left\n", rows.len(), left.len()));
        if !left.is_empty() {
            let shown: Vec<&str> = left.iter().take(8).map(String::as_str).collect();
            let more = if left.len() > 8 { format!("; and {} more", left.len() - 8) } else { String::new() };
            out.push_str(&format!("   left:     {}{more}\n", shown.join("; ")));
        }
        out.push_str(&format!(
            "   lectures: {} covered, {} still to play   notes: {}\n",
            count("SELECT COUNT(*) FROM lectures WHERE course = ?1 AND covered_by != 'pending'", course),
            count("SELECT COUNT(*) FROM lectures WHERE course = ?1 AND covered_by = 'pending'", course),
            count("SELECT COUNT(*) FROM notes WHERE course = ?1", course)
        ));
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Outcomes are counted per situation and action, and an action with only failures stands out.
    #[test]
    fn outcomes_are_counted() {
        let c = Connection::open_in_memory().unwrap();
        schema(&c).unwrap();
        for ok in [false, false, false, true] {
            outcome_in(&c, "model_action", "file", "click:download", ok, "");
        }
        for _ in 0..4 {
            outcome_in(&c, "model_action", "file", "click:more options", false, "");
        }
        outcome_in(&c, "tick", "outline", "status button", true, "Chapter 1");
        assert_eq!(track_in(&c, "model_action", "file", "click:download"), (1, 4));
        assert_eq!(track_in(&c, "model_action", "file", "click:more options"), (0, 4));
        assert_eq!(track_in(&c, "model_action", "outline", "click:download"), (0, 0), "another situation has its own record");
        let book = playbook_in(&c);
        assert_eq!(book.len(), 3);
        assert_eq!(book[0].4, 4, "the most tried action comes first");
    }

    /// A note that repeats an earlier one is found; a note on another step of the same topic is not.
    #[test]
    fn duplicate_notes() {
        let c = Connection::open_in_memory().unwrap();
        schema(&c).unwrap();
        let body = "# Intervention Mapping Step 1\n\n> Needs assessment identifies the health problem and its determinants.\n\nNeeds assessment builds a logic model of the problem and its determinants for the target population.";
        c.execute("INSERT INTO notes(path, course, title, quote, body, at) VALUES ('a.md', 'X', 'Intervention Mapping Step 1', 'q1', ?1, 0)", [body]).unwrap();
        let again = "Needs assessment builds a logic model of the health problem and its determinants for the target population.";
        assert!(similar_in(&c, "X", "Needs assessment in intervention planning", "q2", again).is_some());
        assert!(similar_in(&c, "X", "Anything", "q1", "different words entirely here").is_some(), "same quote");
        let step2 = "Performance objectives state what participants must do. Change objectives combine them with determinants in a matrix.";
        assert!(similar_in(&c, "X", "Intervention Mapping Step 2", "q3", step2).is_none());
        assert!(similar_in(&c, "Y", "Intervention Mapping Step 1", "q1", body).is_none(), "other course");
    }
}
