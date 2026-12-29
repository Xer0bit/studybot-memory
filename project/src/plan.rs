//! The agent's plan. Each course in the goal has four stages: find the material, read it, write notes, and cover the lecture
//! videos. Every stage is worked out from what is really saved on disk, so the plan cannot drift from the facts. A stage is
//! done, todo, or failed (with a reason written by the harness). The run may finish only when every course has every stage
//! done or failed.
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

const FILE: &str = "knowledge/plan.json";
const COURSES: &str = "knowledge/courses";
/// Videos come before documents: the goal is the lectures, and slides only support the notes.
const STAGES: [&str; 5] = ["find", "walk", "videos", "read", "notes"];

/// One item on a course outline. Skipped items (assessments) are never opened.
#[derive(Serialize, Deserialize, Clone)]
pub struct Item {
    pub title: String,
    pub href: String,
    pub visited: bool,
    pub skip: bool,
    /// The portal's own progress mark for the item: "Not started", "Started" or "Completed" ("" when unknown).
    #[serde(default)]
    pub status: String,
}

/// Lecture items first, then items the student has not started, so covered work is left for last.
fn order(i: &Item) -> (bool, bool) {
    (!is_lecture(&i.title), i.status == "Started")
}

/// A title that looks like a lecture or video: these are opened first.
pub fn is_lecture(title: &str) -> bool {
    let t = title.to_lowercase();
    ["video", "lecture", "recording", "mp4", "vod", "les"].iter().any(|w| t.contains(w))
}

/// The folder for a course, created when needed.
pub fn course_folder(name: &str) -> PathBuf {
    course_dir(name).unwrap_or_else(|| PathBuf::from(COURSES).join(slug(name)))
}

/// The saved outline of a course.
pub fn outline(course: &str) -> Vec<Item> {
    fs::read_to_string(course_folder(course).join("outline.json")).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default()
}

pub fn save_outline(course: &str, items: &[Item]) -> Result<(), String> {
    let dir = course_folder(course);
    fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let body = serde_json::to_vec_pretty(items).map_err(|e| e.to_string())?;
    fs::write(dir.join("outline.json"), body).map_err(|e| e.to_string())
}

/// Stages closed as failed, with the reason. Key: "course-slug|stage".
#[derive(Serialize, Deserialize, Default)]
struct Closed {
    failed: BTreeMap<String, String>,
}

fn load() -> Closed {
    fs::read_to_string(FILE).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default()
}

fn save(c: &Closed) -> Result<(), String> {
    if let Some(dir) = Path::new(FILE).parent() {
        fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    }
    let body = serde_json::to_vec_pretty(c).map_err(|e| e.to_string())?;
    fs::write(FILE, body).map_err(|e| format!("{FILE}: {e}"))
}

pub fn slug(s: &str) -> String {
    let mut out = String::new();
    for c in s.chars() {
        if c.is_ascii_alphanumeric() {
            out.push(c.to_ascii_lowercase());
        } else if !out.ends_with('-') {
            out.push('-');
        }
    }
    out.trim_matches('-').to_string()
}

/// Course names the goal asks for, from "Cover these open courses: A, B, C. ...".
pub fn goal_courses(goal: &str) -> Vec<String> {
    let Some(start) = goal.find("courses:") else { return Vec::new() };
    let rest = &goal[start + "courses:".len()..];
    let list = rest.split(". ").next().unwrap_or("");
    list.split(',').map(|c| c.trim().trim_end_matches('.').to_string()).filter(|c| !c.is_empty()).collect()
}

/// The saved folder of a course, found by its name.
fn course_dir(name: &str) -> Option<PathBuf> {
    let key = slug(name);
    // Several folders can contain the slug ("behavioural-interventions-dl" and "...-4324-2627"): the exact one, or else the
    // shortest name, is the course's own folder.
    fs::read_dir(COURSES)
        .ok()?
        .flatten()
        .map(|d| d.path())
        .filter(|p| p.file_name().map(|n| n.to_string_lossy().contains(&key)).unwrap_or(false))
        .min_by_key(|p| p.file_name().map(|n| n.len()).unwrap_or(usize::MAX))
}

/// Sorted names of the files in a folder.
fn names(dir: PathBuf) -> Vec<String> {
    let mut v: Vec<String> = fs::read_dir(dir)
        .map(|rd| rd.flatten().filter(|e| e.path().is_file()).map(|e| e.file_name().to_string_lossy().into_owned()).collect())
        .unwrap_or_default();
    v.sort();
    v
}

/// A text's name without its ".txt" suffix: the name the agent reads it by.
fn base(text_file: &str) -> &str {
    text_file.strip_suffix(".txt").unwrap_or(text_file)
}

/// Whether the agent has read a text at least once, under any "course/file" key.
fn was_read(reads: &BTreeMap<String, usize>, text: &str) -> bool {
    reads.iter().any(|(k, n)| *n > 0 && (k.ends_with(&format!("/{text}")) || k.ends_with(&format!("/{text}.txt"))))
}

/// True when an item's own saved text has been read by the agent: the item is studied, so its progress mark in Blackboard can
/// be ticked. The text is named after the item ("ITS.pdf" has "ITS.pdf.txt"), and an item shown without its extension
/// ("IST_Les2") matches "IST_Les2.pptx.txt".
pub fn item_read(course: &str, title: &str, reads: &BTreeMap<String, usize>) -> bool {
    let Some(dir) = course_dir(course) else { return false };
    let processed = crate::db::texts_with_notes(course);
    let from_item: Vec<String> = crate::db::item_texts(course, title).iter().map(|t| t.to_lowercase()).collect();
    let title = title.to_lowercase();
    names(dir.join("text")).iter().any(|f| {
        let name = base(f);
        let lower = name.to_lowercase();
        let is_item = lower == title || lower.starts_with(&format!("{title}.")) || from_item.contains(&lower);
        is_item && (was_read(reads, name) || processed.contains(name))
    })
}

/// True when an item is studied: its own text was read or processed, or it is a lecture gallery whose recordings are all covered.
pub fn item_finished(course: &str, title: &str, reads: &BTreeMap<String, usize>) -> bool {
    let lower = title.to_lowercase();
    if lower.contains("kaltura") || lower.contains("lecture recordings") {
        // "Nothing pending" only means something if the gallery's recordings were listed: a course whose gallery was never
        // opened has no pending lectures either.
        let (_, pending) = crate::db::lecture_counts(course);
        return crate::db::kaltura_lectures(course) > 0 && pending == 0;
    }
    item_read(course, title, reads) || crate::db::reviewed(course).contains(title)
}

/// Where an item stands, in words for the progress report: an assessment (never touched), a lecture gallery, an item that is
/// studied and only needs its tick, or an item with no material yet.
pub fn item_state(course: &str, title: &str, reads: &BTreeMap<String, usize>) -> &'static str {
    let lower = title.to_lowercase();
    if ["assignment", "exam", "test", "quiz", "evaluation", "grade", "submit"].iter().any(|w| lower.contains(w)) {
        "assessment"
    } else if lower.contains("kaltura") || lower.contains("lecture recordings") {
        if item_finished(course, title, reads) { "ready to tick" } else { "lectures still to play" }
    } else if item_finished(course, title, reads) {
        "studied, ready to tick"
    } else {
        "no material yet"
    }
}

/// The next item of a goal course that still has no material: a file or document page of its own, not an assessment, not
/// finished, and not already given three steps (`tries` holds one entry per step spent on an item).
pub fn next_material_item(goal: &str, reads: &BTreeMap<String, usize>, tries: &[String]) -> Option<(String, Item)> {
    for course in goal_courses(goal) {
        for item in outline(&course) {
            let own_page = item.href.contains("/file/") || item.href.contains("/document/");
            let key = format!("{course}|{}", item.title);
            if !own_page || item.skip || item.status == "Completed" || tries.iter().filter(|t| **t == key).count() >= 3 {
                continue;
            }
            if !item_finished(&course, &item.title, reads) {
                return Some((course, item));
            }
        }
    }
    None
}

/// The next finished item that is not ticked in Blackboard yet: its course, the page that shows its circle, and its title.
/// An item is tried at most twice (`tries`), so a page that does not show its circle cannot be opened for ever.
pub fn next_unticked(goal: &str, reads: &BTreeMap<String, usize>, marked: &[String], tries: &[String]) -> Option<(String, String, String)> {
    for course in goal_courses(goal) {
        for (title, href) in crate::db::open_items(&course) {
            let key = format!("{course}|{title}");
            if marked.contains(&key) || tries.iter().filter(|t| **t == key).count() >= 2 {
                continue;
            }
            if item_finished(&course, &title, reads) {
                return Some((course, href, title));
            }
        }
    }
    None
}

/// One stage of one course: its status ("done", "todo" or "failed") and what to do next.
pub struct Stage {
    pub name: &'static str,
    pub status: &'static str,
    pub next: String,
}

/// The four stages of a course, worked out from disk, the read record, and any stage closed as failed.
pub fn stages(course: &str, reads: &BTreeMap<String, usize>) -> Vec<Stage> {
    let closed = load();
    let dir = course_dir(course);
    let (files, texts, notes, audio) = match &dir {
        Some(d) => (names(d.join("files")), names(d.join("text")), names(d.join("notes")), names(d.join("audio"))),
        None => (Vec::new(), Vec::new(), Vec::new(), Vec::new()),
    };
    let text_names: Vec<String> = texts.iter().map(|t| base(t).to_string()).collect();
    // A text the note pipeline has processed counts as read and noted, however it was read.
    let processed = crate::db::texts_done(course);
    let unread: Vec<String> = text_names.iter().filter(|t| !was_read(reads, t) && !processed.contains(t.as_str())).cloned().collect();
    let key = slug(course);

    let mut out = Vec::new();
    for stage in STAGES {
        let reason = closed.failed.get(&format!("{key}|{stage}"));
        let (status, next) = if let Some(r) = reason {
            ("failed", format!("closed: {r}"))
        } else {
            match stage {
                "find" => {
                    if files.len() + texts.len() > 0 {
                        ("done", String::new())
                    } else {
                        ("todo", "Open the course content and collect a study file, or open a page that holds the study text.".to_string())
                    }
                }
                "walk" => {
                    // Opening every item and waiting a second read nothing and saved nothing. Items are reviewed, ticked and
                    // noted by their own steps, so there is no separate walk.
                    ("done", String::new())
                }
                "read" => {
                    if text_names.is_empty() {
                        ("todo", "Nothing to read yet: collect study material first.".to_string())
                    } else if unread.is_empty() {
                        ("done", String::new())
                    } else {
                        ("todo", format!("Read with read_file: {}", unread.join(", ")))
                    }
                }
                "notes" => {
                    if !text_names.is_empty() && (notes.len() >= text_names.len() || text_names.iter().all(|t| processed.contains(t.as_str()))) {
                        ("done", String::new())
                    } else if text_names.is_empty() {
                        ("todo", "Nothing to write notes from yet.".to_string())
                    } else {
                        ("todo", format!("Write notes from the read texts ({} saved, {} notes so far): {}", text_names.len(), notes.len(), text_names.join(", ")))
                    }
                }
                _ => {
                    // The database knows which recordings the gallery lists and which are still to play.
                    let (_, pending) = crate::db::lecture_counts(course);
                    if pending > 0 {
                        ("todo", format!("Play the lectures not covered yet ({pending} left): {}", crate::db::lecture_pending(course).join("; ")))
                    } else if !audio.is_empty() {
                        ("done", String::new())
                    } else {
                        ("todo", "Find a lecture video on the course pages and watch it with video. If there is none, leave it.".to_string())
                    }
                }
            }
        };
        out.push(Stage { name: stage, status, next });
    }
    out
}

/// The first stage of a course that is neither done nor failed.
pub fn next_stage(course: &str, reads: &BTreeMap<String, usize>) -> Option<&'static str> {
    stages(course, reads).into_iter().find(|s| s.status == "todo").map(|s| s.name)
}

/// Opens a stage again that was closed as failed, for example when the sync finds lectures still to play.
pub fn reopen(course: &str, stage: &str) -> Result<(), String> {
    let mut c = load();
    if c.failed.remove(&format!("{}|{stage}", slug(course))).is_some() {
        save(&c)?;
    }
    Ok(())
}

/// Closes a stage as failed, with the reason. The agent moves on to the next stage.
pub fn fail(course: &str, stage: &str, reason: &str) -> Result<(), String> {
    let mut c = load();
    c.failed.insert(format!("{}|{stage}", slug(course)), reason.to_string());
    save(&c)
}

/// A value that changes whenever something is saved for the course. Used to notice a course that makes no progress.
pub fn signature(course: &str, reads: &BTreeMap<String, usize>) -> String {
    let st: Vec<&str> = stages(course, reads).iter().map(|s| s.status).collect();
    let read_total: usize = reads.values().sum();
    format!("{}|{read_total}", st.join(","))
}

/// The whole plan for the prompt: every goal course with its stages and what to do next.
pub fn plan_json(goal: &str, reads: &BTreeMap<String, usize>) -> Value {
    Value::Array(
        goal_courses(goal)
            .into_iter()
            .map(|course| {
                let st = stages(&course, reads);
                let next = st.iter().find(|s| s.status == "todo").map(|s| s.name);
                json!({
                    "course": course,
                    "next_stage": next,
                    "stages": st.iter().map(|s| json!({ "stage": s.name, "status": s.status, "next": s.next })).collect::<Vec<_>>(),
                })
            })
            .collect(),
    )
}

/// True when every course has every stage done or failed. Otherwise the list of what is still to do.
pub fn complete(goal: &str, reads: &BTreeMap<String, usize>) -> (bool, Vec<String>) {
    let mut todo = Vec::new();
    for course in goal_courses(goal) {
        for s in stages(&course, reads) {
            if s.status == "todo" {
                todo.push(format!("{course} / {}: {}", s.name, s.next));
            }
        }
    }
    (todo.is_empty(), todo)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Prints what the agent would tick next, and every finished-but-unticked item, from the saved state and the database.
    /// Run with: cargo test unticked_on_saved -- --nocapture
    #[test]
    fn unticked_on_saved_state() {
        let goal = "Cover these open courses: Behavioural Interventions_DL, Intelligent Solutions in Transportation_DL, Sustainable Transportation Policy_DL, Transport Infrastructure_DL. For each course.";
        let reads = crate::harness::progress().0;
        for course in goal_courses(goal) {
            for (title, href) in crate::db::open_items(&course) {
                println!("{:<45} {:<62} finished={}", course, title, item_finished(&course, &title, &reads));
                let _ = href;
            }
        }
        println!("NEXT: {:?}", next_unticked(goal, &reads, &[], &[]).map(|(c, _, t)| (c, t)));
    }

    /// An item is ticked only when its own saved text has been read.
    #[test]
    fn item_read_matches_the_items_own_text() {
        let course = "Intelligent Solutions in Transportation_DL";
        let mut reads = BTreeMap::new();
        reads.insert("intelligent-solutions-in-transportation-dl/Introduction_to_IST_Les1.pptx".to_string(), 1);
        assert!(item_read(course, "Introduction_to_IST_Les1.pptx", &reads));
        assert!(!item_read(course, "Introduction_to_IST_Les1.pptx", &BTreeMap::new()), "its text was not read yet");
        assert!(!item_read(course, "Work Session1", &reads), "an item with no text of its own is never ticked");
    }

    /// Prints the plan for the goal against the saved course folders. Run with: cargo test plan_on_saved -- --nocapture
    #[test]
    fn plan_on_saved_folders() {
        let goal = "Cover these open courses: Behavioural Interventions_DL, Intelligent Solutions in Transportation_DL, Sustainable Transportation Policy_DL, Transport Infrastructure_DL. For each course.";
        let mut reads = BTreeMap::new();
        reads.insert("behavioural-interventions-dl/Chapter 1.pdf".to_string(), 1);
        println!("{}", serde_json::to_string_pretty(&plan_json(goal, &reads)).unwrap());
        let (done, todo) = complete(goal, &reads);
        println!("complete={done} todo={}", todo.len());
    }
}

/// The next outline item the code itself should open: the first course whose next stage is walking or videos, with its
/// first open item (lecture items first; the videos stage takes lecture items only).
pub fn next_driver_item(goal: &str, reads: &BTreeMap<String, usize>) -> Option<(String, &'static str, Item)> {
    for course in goal_courses(goal) {
        let Some(stage) = next_stage(&course, reads) else { continue };
        if stage != "videos" {
            continue;
        }
        let mut open: Vec<Item> = outline(&course).into_iter().filter(|i| !i.visited && !i.skip).collect();
        if stage == "videos" {
            open.retain(|i| is_lecture(&i.title));
        }
        open.sort_by_key(|i| order(i));
        if let Some(item) = open.into_iter().next() {
            return Some((course, stage, item));
        }
        // No lecture on the outline, but the gallery still has recordings to play: the course page itself is the item.
        if stage == "videos" {
            let pending = crate::db::lecture_counts(&course).1;
            if let (true, Some(href)) = (pending > 0, crate::db::course_outline(&course)) {
                let title = format!("Lecture recordings ({pending} to play)");
                return Some((course, stage, Item { title, href, visited: false, skip: false, status: "gallery".into() }));
            }
        }
    }
    None
}

/// Marks an outline item as visited, so the walk moves on to the next one.
pub fn mark_visited(course: &str, href: &str) -> Result<(), String> {
    let target = href.split('?').next().unwrap_or("").to_string();
    let mut items = outline(course);
    for i in items.iter_mut() {
        if i.href.split('?').next().unwrap_or("") == target {
            i.visited = true;
        }
    }
    save_outline(course, &items)
}

/// The next saved text the code itself should read: the first course whose next stage is read, and its first unread text.
pub fn next_read_file(goal: &str, reads: &BTreeMap<String, usize>) -> Option<(String, String)> {
    let _ = reads;
    // Notes come first: any saved text without notes is turned into notes now, whatever stage the course is at. A text the
    // model read earlier still counts as unprocessed: the pipeline skips any note that repeats one already written.
    for course in goal_courses(goal) {
        let Some(dir) = course_dir(&course) else { continue };
        let processed = crate::db::texts_done(&course);
        for t in names(dir.join("text")) {
            let b = base(&t).to_string();
            if !processed.contains(&b) {
                return Some((course, b));
            }
        }
    }
    None
}
