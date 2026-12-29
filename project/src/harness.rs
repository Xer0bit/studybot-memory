//! The harness. Jev reads the current page and decides the next action; the code only carries that action out in
//! Firefox and records it. Study material is downloaded, moved into its course folder, its text is extracted, and
//! notes are only written from text the agent has actually read (each note must quote it).
//! Loop: snapshot -> Jev picks one action -> run it -> log -> save state -> repeat.
use crate::discover::is_login;
use crate::ff::{self, Session};
use crate::jev;
use crate::lectures;
use crate::ledger;
use crate::llm;
use crate::memory;
use crate::plan;
use crate::trace;
use crate::vector;
use dsx::config::write_atomic;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::{BTreeMap, HashSet};
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::thread::sleep;
use std::time::Duration;

const LOG: &str = "knowledge/harness-log.md";
const STATE: &str = "knowledge/agent-state.json";
const DOWNLOADS: &str = "knowledge/downloads";
const COURSES: &str = "knowledge/courses";
const ASSESSMENT_STOP: f64 = 0.5;
/// Jev progress score an action needs to run.
const PROGRESS_MIN: f64 = 0.35;
/// Empty pages the agent waits for before it stops and asks the student.
const EMPTY_LIMIT: usize = 3;
/// Pause between actions, so the site is not hit with requests in quick bursts.
const ACTION_PAUSE: Duration = Duration::from_millis(2500);
/// Page loads (goto) allowed within the last ten actions.
const GOTO_LIMIT: usize = 3;
/// Reading and note steps in a row before the agent must act in the browser.
const READ_STREAK_LIMIT: usize = 2;
/// Minimum characters a page must show before its text is saved as course material. This is a floor only: a navigation
/// page of about 670 characters still passes it, so menu-only captures are not fully prevented yet.
const MIN_PAGE_TEXT: usize = 200;
/// Times a failed run is retried from its saved position before the agent stops and leaves the browser open.
const MAX_ATTEMPTS: usize = 5;
/// Failed video attempts per course before the videos stage is closed.
const VIDEO_TRIES: usize = 3;

/// How many of the most recent actions were reads or notes, with no browser action between them.
fn reading_streak(history: &[String]) -> usize {
    history
        .iter()
        .rev()
        .take_while(|h| h.contains("| read_file") || h.contains("| save_note") || h.contains("| select_text") || h.contains("| read_page"))
        .count()
}

/// File endings of lecture media that is transcribed when downloaded.
const MEDIA_EXT: [&str; 6] = [".mp4", ".mkv", ".webm", ".mov", ".m4a", ".mp3"];

/// Extracts the audio of a downloaded lecture and transcribes it locally with Whisper. The transcript is saved as course
/// text named after the video file, so read_file finds it like any other file.
fn transcribe_media(course: &str, media: &Path, name: &str) -> Result<(), String> {
    let folder = plan::course_folder(course);
    let audio = folder.join("audio");
    let texts = folder.join("text");
    fs::create_dir_all(&audio).map_err(|e| e.to_string())?;
    fs::create_dir_all(&texts).map_err(|e| e.to_string())?;
    let stem = Path::new(name).file_stem().unwrap_or_default().to_string_lossy().into_owned();
    let wav = audio.join(format!("{stem}.wav"));
    let ff = Command::new(crate::tools::path("ffmpeg"))
        .args(["-y", "-loglevel", "error", "-i"])
        .arg(media)
        .args(["-vn", "-ac", "1", "-ar", "16000"])
        .arg(&wav)
        .status()
        .map_err(|e| format!("ffmpeg: {e}"))?;
    if !ff.success() {
        return Err("ffmpeg could not read the video".into());
    }
    let whisper = crate::tools::path("whisper");
    let w = Command::new(&whisper)
        .arg(&wav)
        .args(["--model", "small", "--output_format", "txt", "--output_dir"])
        .arg(&texts)
        .status()
        .map_err(|e| format!("{whisper}: {e}"))?;
    if !w.success() {
        return Err("whisper could not transcribe the audio".into());
    }
    fs::rename(texts.join(format!("{stem}.txt")), texts.join(format!("{name}.txt"))).map_err(|e| e.to_string())?;
    log(&format!("transcribed lecture: {name}"))?;
    Ok(())
}

/// The actions the model may ask for. The code does the rest itself: notes, ticks, lectures and moving between courses.
pub(crate) const MODEL_ACTIONS: [&str; 14] =
    ["click", "dblclick", "hover", "select", "press", "wait", "scroll", "goto", "back", "download", "read_page", "select_text", "done", "ask_user"];

/// What kind of page an address is: the situation an action is judged in.
fn page_kind(url: &str) -> &'static str {
    if url.contains("/lti/launchFrame") || url.contains("kaltura.com") {
        "gallery"
    } else if url.contains("/outline") {
        "outline"
    } else if url.contains("/file/") {
        "file"
    } else if url.contains("/document/") {
        "document"
    } else if url.trim_end_matches('/').ends_with("/ultra/course") {
        "courses"
    } else {
        "other"
    }
}

/// An action as the learning record names it: "click:download", "goto:https://...". Only what matters for telling attempts apart.
fn action_desc(a: &Value) -> String {
    let action = a["action"].as_str().unwrap_or("");
    match action {
        "goto" => format!("goto:{}", a["url"].as_str().unwrap_or("").split('?').next().unwrap_or("")),
        "click" | "dblclick" | "hover" | "select" | "type" | "download" | "select_text" => format!("{action}:{}", norm_words(a["target_text"].as_str().unwrap_or(""))),
        _ => action.to_string(),
    }
}

/// What the system has counted for this kind of page: what worked at least twice, and what failed three times or more with no success.
fn evidence_for(kind: &str) -> Value {
    let book = crate::db::playbook();
    let line = |a: &str, ok: i64, total: i64| format!("{a}: worked {ok} of {total} times");
    let worked: Vec<String> = book.iter().filter(|(k, s, _, ok, total)| k == "model_action" && s == kind && *ok >= 2 && ok * 2 >= *total).take(6).map(|(_, _, a, ok, t)| line(a, *ok, *t)).collect();
    let failed: Vec<String> = book.iter().filter(|(k, s, _, ok, total)| k == "model_action" && s == kind && *total >= 3 && *ok == 0).take(6).map(|(_, _, a, ok, t)| line(a, *ok, *t)).collect();
    json!({ "worked_on_this_kind_of_page": worked, "failed_every_time_on_this_kind_of_page": failed })
}

/// Words of a text in lowercase, without punctuation, so two texts can be compared whatever their spacing or case.
fn norm_words(s: &str) -> String {
    s.to_lowercase().split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty()).collect::<Vec<_>>().join(" ")
}

/// Checks a model decision against the page before it is carried out, so a made-up control, quote or address never reaches the
/// browser. The model must say what it sees (an "observation" that is really on the page); when it acts on a control it must
/// name it ("target_text" must match that control's own text); and it may only go to an address that is a link on the page or
/// already known. Returns the reason when the decision is not grounded.
fn validate_action(a: &Value, page: &Value, known_urls: &[String]) -> Result<(), String> {
    let action = a["action"].as_str().unwrap_or("");
    if !MODEL_ACTIONS.contains(&action) {
        return Err(format!("`{action}` is not available to you. Use one of: {}.", MODEL_ACTIONS.join(", ")));
    }
    let on_control = ["click", "dblclick", "hover", "select", "type", "download", "select_text"];
    if !on_control.contains(&action) && !["goto", "video"].contains(&action) {
        return Ok(());
    }
    let controls = page["controls"].as_array().cloned().unwrap_or_default();
    let mut haystack = norm_words(page["text"].as_str().unwrap_or(""));
    for c in &controls {
        haystack.push(' ');
        haystack.push_str(&norm_words(c["text"].as_str().unwrap_or("")));
    }
    let observation = a["observation"].as_str().unwrap_or("").trim();
    let words: Vec<String> = norm_words(observation).split(' ').filter(|w| w.chars().count() >= 4).map(String::from).collect();
    if words.len() < 2 {
        return Err("Before acting, say what you see: give an \"observation\" of a few words quoted from the page text or a control.".into());
    }
    let found = words.iter().filter(|w| haystack.contains(w.as_str())).count();
    if (found as f64) < 0.7 * words.len() as f64 {
        return Err(format!("Your observation \"{observation}\" is not on this page ({found} of {} key words found). Read the page text and the controls again, then decide.", words.len()));
    }
    if on_control.contains(&action) {
        let Some(i) = a["index"].as_u64() else { return Err("This action needs a control number (index).".into()) };
        let Some(control) = controls.get(i as usize) else {
            return Err(format!("There is no control {i}: this page has controls 0 to {}.", controls.len().saturating_sub(1)));
        };
        let (have, want) = (norm_words(control["text"].as_str().unwrap_or("")), norm_words(a["target_text"].as_str().unwrap_or("")));
        if want.is_empty() {
            return Err(format!("Name the control you act on: give \"target_text\", the text of control {i}."));
        }
        if !(have.contains(&want) || want.contains(&have)) {
            return Err(format!("Control {i} says \"{}\", not \"{}\". Pick the control whose text matches what you mean.", control["text"].as_str().unwrap_or(""), a["target_text"].as_str().unwrap_or("")));
        }
        // A control that leads off the portal (a university website, an outside site) is never followed.
        let href = control["href"].as_str().unwrap_or("");
        if href.starts_with("http") && !portal_address(href) {
            return Err(format!("Control {i} leads outside the Blackboard portal ({href}). Choose a control on the portal instead."));
        }
    }
    if action == "goto" {
        let base = |s: &str| s.split('?').next().unwrap_or("").trim_end_matches('/').to_string();
        let to = base(a["url"].as_str().unwrap_or(""));
        if !portal_address(&to) {
            return Err("That address is outside the Blackboard portal (bb.uhasselt.be). StudyBot never leaves the portal.".into());
        }
        let known = controls.iter().any(|c| base(c["href"].as_str().unwrap_or("")) == to) || known_urls.iter().any(|k| base(k) == to);
        if to.is_empty() || !known {
            return Err("That address is not a link on this page and not a page seen before. Go only to a link you can see on the page.".into());
        }
    }
    Ok(())
}

/// True for an address on the Blackboard portal itself (https://bb.uhasselt.be/...). Anything else, including the
/// university's public website, is outside what the agent may visit.
fn portal_address(url: &str) -> bool {
    let Some(rest) = url.strip_prefix("https://") else { return false };
    rest.split(['/', '?']).next().unwrap_or("") == "bb.uhasselt.be"
}

/// The id in a course page address: "/ultra/courses/_21007_1/outline" gives "_21007_1".
fn course_id(url: &str) -> Option<&str> {
    url.split("/ultra/courses/").nth(1)?.split('/').next().filter(|s| s.starts_with('_'))
}

/// True when the address is a page of a course that is not in `outlines` (the goal courses). Other pages are never off the goal.
fn off_goal_in(url: &str, outlines: &[(String, String)]) -> bool {
    match course_id(url) {
        Some(id) if !outlines.is_empty() => !outlines.iter().any(|(_, o)| course_id(o) == Some(id)),
        _ => false,
    }
}

/// The goal course a page address belongs to, by the course id in the address.
fn goal_course_at(url: &str) -> Option<String> {
    let id = course_id(url)?;
    crate::db::course_outlines().into_iter().find(|(_, o)| course_id(o) == Some(id)).map(|(name, _)| name)
}

fn off_goal(url: &str) -> bool {
    off_goal_in(url, &crate::db::course_outlines())
}

/// Where to go from a page of a course outside the goal: the outline of the first goal course with work left, else the first.
fn off_goal_home(url: &str, goal: &str, reads: &BTreeMap<String, usize>) -> Option<String> {
    let outlines = crate::db::course_outlines();
    if !off_goal_in(url, &outlines) {
        return None;
    }
    let courses = goal_courses(goal);
    let pick = courses.iter().find(|c| plan::next_stage(c, reads).is_some()).or(courses.first())?;
    outlines.iter().find(|(name, _)| name == pick).map(|(_, o)| o.clone())
}

#[cfg(test)]
mod goal_tests {
    use super::*;

    /// The prompt and the harness describe the same agent: the same actions, the fields the gate checks, and no steps the code now
    /// does by itself.
    #[test]
    fn prompt_matches_the_harness() {
        let prompt = fs::read_to_string("prompts/agent.md").unwrap();
        let line = prompt.lines().find(|l| l.contains("\"action\":")).expect("the schema has an action line");
        let mut named: Vec<&str> = line.split('"').skip(3).step_by(2).collect();
        named.sort();
        let mut allowed = MODEL_ACTIONS.to_vec();
        allowed.sort();
        assert_eq!(named, allowed, "the actions in prompts/agent.md must be exactly the actions the harness allows");
        for needed in ["observation", "target_text", "task", "Status for", "read_page"] {
            assert!(prompt.contains(needed), "the prompt must mention {needed}");
        }
        for obsolete in ["save_note", "read_file", "citable_sentences", "watch every lecture", "quote_id"] {
            assert!(!prompt.contains(obsolete), "the prompt still mentions {obsolete}, which the code now handles");
        }
        assert_eq!(SYSTEM, prompt, "the built-in fallback must be the file");
    }

    #[test]
    fn actions_outside_the_list_are_refused() {
        let page = json!({ "text": "x", "controls": [] });
        for gone in ["save_note", "read_file", "video", "type"] {
            let err = validate_action(&json!({ "action": gone }), &page, &[]).unwrap_err();
            assert!(err.contains("not available"), "{gone}: {err}");
        }
    }

    fn page() -> Value {
        json!({ "text": "Course content Handbook Assignment Lecture recordings Kaltura Media Gallery",
                "controls": [ { "i": 0, "text": "Handbook", "href": "https://bb.uhasselt.be/ultra/courses/_21005_1/outline" },
                              { "i": 1, "text": "Assignment", "href": "" } ] })
    }

    /// The gate lets a grounded decision through and stops a made-up control, name, observation or address.
    #[test]
    fn invented_decisions_are_rejected() {
        let known = vec!["https://bb.uhasselt.be/ultra/course".to_string()];
        let good = json!({ "action": "click", "index": 0, "target_text": "Handbook", "observation": "Course content Handbook Assignment" });
        assert!(validate_action(&good, &page(), &known).is_ok());
        let no_such = json!({ "action": "click", "index": 7, "target_text": "Handbook", "observation": "Course content Handbook" });
        assert!(validate_action(&no_such, &page(), &known).unwrap_err().contains("no control 7"));
        let wrong_name = json!({ "action": "click", "index": 1, "target_text": "Handbook", "observation": "Course content Handbook" });
        assert!(validate_action(&wrong_name, &page(), &known).unwrap_err().contains("says"));
        let invented = json!({ "action": "click", "index": 0, "target_text": "Handbook", "observation": "The calendar shows the exam dates for March" });
        assert!(validate_action(&invented, &page(), &known).unwrap_err().contains("not on this page"));
        let silent = json!({ "action": "click", "index": 0, "target_text": "Handbook" });
        assert!(validate_action(&silent, &page(), &known).is_err(), "no observation, no action");
        let made_up_url = json!({ "action": "goto", "url": "https://bb.uhasselt.be/ultra/courses/_99999_1/outline", "observation": "Course content Handbook" });
        assert!(validate_action(&made_up_url, &page(), &known).unwrap_err().contains("not a link"));
        let known_url = json!({ "action": "goto", "url": "https://bb.uhasselt.be/ultra/course", "observation": "Course content Handbook" });
        assert!(validate_action(&known_url, &page(), &known).is_ok());
        let scroll = json!({ "action": "scroll", "amount": 800 });
        assert!(validate_action(&scroll, &page(), &known).is_ok(), "actions that need no target are not gated");
    }

    #[test]
    fn pages_outside_the_goal_are_found() {
        let goal = vec![("Sustainable".to_string(), "https://bb.uhasselt.be/ultra/courses/_21007_1/outline".to_string())];
        assert!(off_goal_in("https://bb.uhasselt.be/ultra/courses/_20182_1/outline", &goal), "Transport Modelling is not a goal course");
        assert!(!off_goal_in("https://bb.uhasselt.be/ultra/courses/_21007_1/file/_706889_1?courseId=_21007_1", &goal));
        assert!(!off_goal_in("https://bb.uhasselt.be/ultra/course", &goal), "the courses list is not a course page");
        assert!(!off_goal_in("https://bb.uhasselt.be/ultra/courses/_20182_1/outline", &[]), "no known courses: never claim a page is off the goal");
    }
}

/// Words that mark a control as outside the study material. Such a control is never clicked.
const OFF_TOPIC: [&str; 16] = [
    "submit", "upload", "exam", "test", "quiz", "assignment", "evaluation", "grade", "mark", "message", "calendar",
    "catalogue", "catalog", "institution", "profile", "sign out",
];
const CHUNK: usize = 16000;
const REPEAT_LIMIT: usize = 3;
/// Steps a course may stay unchanged before its next stage is closed as failed.
const STALL_STEPS: usize = 30;
/// Long files are skimmed, not read cover to cover: after this many chunks the agent must write notes and move on.
const MAX_CHUNKS_PER_FILE: usize = 2;

/// Where the agent got to. Saved after every step, so a restart carries on from the same page and step.
#[derive(Serialize, Deserialize, Default)]
#[serde(default)]
struct State {
    step: usize,
    last_url: String,
    course: String,
    visited: Vec<String>,
    history: Vec<String>,
    clicks: Vec<String>,
    /// how many chunks of each saved file ("course/file") the agent has read so far
    reads: BTreeMap<String, usize>,
    /// the most recent actions as "action|control|file|url", for loop detection
    sigs: Vec<String>,
    /// how many actions in a row were blocked for repeating
    blocked: usize,
    /// the question the agent asked the student and is waiting on; the next start's goal text is the answer
    waiting: String,
    /// failed video attempts per course; the videos stage closes after three
    video_fails: BTreeMap<String, usize>,
    /// the decision of the last planning step: act, pause, or ask
    decision: String,
    /// per course: the last progress signature and how many steps it has stayed the same
    stall: BTreeMap<String, (String, usize)>,
    /// quotes rejected in a row; after three, the agent must move on
    quote_rejects: usize,
    /// "course|item" for every item whose Blackboard progress mark the agent has already tried to tick
    marked: Vec<String>,
    /// "course|item" once for each time the agent opened an item's page only to tick it
    mark_tries: Vec<String>,
    /// "course|item" once for each model step spent getting that item's material (3 at most per item)
    acquire_tries: Vec<String>,
}

/// An action repeated this many times in a row is blocked.
const REPEAT_BLOCK: usize = 3;
/// After this many blocked actions in a row the run stops and asks the student.
const BLOCK_LIMIT: usize = 6;

/// True when the page has no text and no controls, which means it did not load.
fn page_is_empty(page: &Value) -> bool {
    page["text"].as_str().unwrap_or("").trim().is_empty() && page["controls"].as_array().map(|c| c.is_empty()).unwrap_or(true)
}

impl State {
    fn load() -> State {
        fs::read_to_string(STATE).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default()
    }

    fn save(&self) -> Result<(), String> {
        let body = serde_json::to_vec_pretty(self).map_err(|e| e.to_string())?;
        write_atomic(Path::new(STATE), &body).map_err(|e| format!("{STATE}: {e}"))
    }
}

/// Numbers every visible control on the page (data-sb="N") and returns the page text, so Jev can refer to controls by number.
const SNAPSHOT_JS: &str = "\
    const els = Array.from(document.querySelectorAll('a[href], button, input, select, textarea, [role=button], [role=link], [role=tab], [role=menuitem]'))\n\
      .filter(e => { const r = e.getBoundingClientRect(); return r.width > 2 && r.height > 2; });\n\
    els.forEach((e, i) => e.setAttribute('data-sb', String(i)));\n\
    return {\n\
      url: location.href, title: document.title,\n\
      text: (document.body ? document.body.innerText : '').replace(/\\n{3,}/g, '\\n\\n').slice(0, 5000),\n\
      controls: els.slice(0, 150).map((e, i) => ({ i: i, tag: e.tagName.toLowerCase(), text: (e.innerText || e.value || e.placeholder || e.getAttribute('aria-label') || '').trim().slice(0, 100), href: e.href || '' }))\n\
    };";

/// Presses a key (Enter, Escape, Tab, ...) on the element that has focus.
const PRESS_JS: &str = "const t = document.activeElement || document.body; \
    ['keydown', 'keyup'].forEach(type => t.dispatchEvent(new KeyboardEvent(type, { key: arguments[0], bubbles: true }))); return true;";

/// Chooses an option in a dropdown: the value given is written to the select and its change event fires.
const SELECT_JS: &str = "const e = document.querySelector('[data-sb=\"' + arguments[0] + '\"]'); if (!e) return false; \
    e.value = arguments[1]; e.dispatchEvent(new Event('change', { bubbles: true })); return true;";

/// Moves the pointer over a control (opens menus that appear on hover).
const HOVER_JS: &str = "const e = document.querySelector('[data-sb=\"' + arguments[0] + '\"]'); if (!e) return false; \
    ['mouseover', 'mouseenter', 'mousemove'].forEach(type => e.dispatchEvent(new MouseEvent(type, { bubbles: true }))); return true;";

/// Double-clicks a control.
const DBLCLICK_JS: &str = "const e = document.querySelector('[data-sb=\"' + arguments[0] + '\"]'); if (!e) return false; \
    e.dispatchEvent(new MouseEvent('dblclick', { bubbles: true })); return true;";

/// Brings one control into the middle of the window, so it can be clicked where it really is.
const SCROLL_INTO_VIEW_JS: &str = "const e = document.querySelector('[data-sb=\"' + arguments[0] + '\"]'); if (!e) return false; e.scrollIntoView({ block: 'center' }); return true;";

/// Selects the text of one control and returns it.
const SELECT_TEXT_JS: &str = "const e = document.querySelector('[data-sb=\"' + arguments[0] + '\"]'); if (!e) return ''; \
    const r = document.createRange(); r.selectNodeContents(e); const sel = window.getSelection(); sel.removeAllRanges(); sel.addRange(r); return sel.toString();";

/// The items of a course outline: links to documents, files and content pages.
const OUTLINE_JS: &str = r#"const st = {}; document.querySelectorAll('button[aria-label^="Status for "]').forEach(b => { const m = b.getAttribute('aria-label').match(/^Status for (.*): ([^:]+)$/); if (m) st[m[1]] = m[2]; }); return Array.from(document.querySelectorAll('a[href]')).map(a => { const t = (a.innerText || '').trim(); return { title: t, href: a.href, status: st[t] || '' }; }).filter(i => i.title && /\/(document|file|content)\//.test(i.href));"#;

/// Selects everything on the page (what Ctrl+A does) and returns the selected text.
const SELECT_ALL_JS: &str = "document.execCommand('selectAll'); return window.getSelection().toString();";

/// The whole visible text of the page, for a slide or document shown in the browser.
const PAGE_TEXT_JS: &str = "const parts = [document.body ? document.body.innerText : '']; \
    document.querySelectorAll('iframe').forEach(f => { try { if (f.contentDocument && f.contentDocument.body) parts.push(f.contentDocument.body.innerText); } catch (e) {} }); \
    document.querySelectorAll('.textLayer').forEach(t => parts.push(t.innerText)); \
    return parts.join('\\n').replace(/\\n{3,}/g, '\\n\\n');";

/// Scrolls the page and every scrollable panel to the bottom, so lazy-loaded items appear.
const SCROLL_BOTTOM_JS: &str = "window.scrollTo(0, document.body.scrollHeight); \
    document.querySelectorAll('*').forEach(e => { if (e.scrollHeight > e.clientHeight + 50) { e.scrollTop = e.scrollHeight; } }); return true;";

/// Scrolls the page by the pixels given (negative scrolls up), so content further down can load and be seen.
const SCROLL_JS: &str = "window.scrollBy(0, arguments[0]); return true;";

const CLICK_JS: &str ="const e = document.querySelector('[data-sb=\"' + arguments[0] + '\"]'); if (e) { e.click(); return true; } return false;";

const TYPE_JS: &str = "const e = document.querySelector('[data-sb=\"' + arguments[0] + '\"]'); if (!e) return false; \
    e.focus(); e.value = arguments[1]; e.dispatchEvent(new Event('input', { bubbles: true })); return true;";

/// Ready when the page has loaded and the course list is no longer showing its loading placeholders.
/// Every media file address on the current page (video elements, sources, and links to video or audio files).
const MEDIA_JS: &str = r#"return Array.from(document.querySelectorAll('video, video source, audio, audio source, a[href], iframe[src]')).map(e => e.src || e.href || '').filter(u => /\.(mp4|m4a|mp3|webm|mov)(\?|$)/i.test(u) || /panopto|stream\.microsoft|sharepoint|youtube|vimeo|mediasite|kaltura|echo360/i.test(u));"#;

const READY_JS: &str ="return document.readyState === 'complete' && !document.querySelector('.courseUnavailable');";

/// The built-in copy of prompts/agent.md (the file is read at run time so it can be edited; this is the fallback).
const SYSTEM: &str = include_str!("../prompts/agent.md");

/// Runs the agent, then has Jev review the run and keep what it learned in memory for the next run.
/// The result of the planning step before a session.
struct Planned {
    decision: String,
    reason: String,
    focus: String,
    question: String,
}

/// Before the browser opens: whether there is work to do is read straight from the plan, which is made from what is really
/// saved. No model decides it. Every stage done or closed: nothing to do. Anything else: act.
fn session_plan(goal: &str, reads: &BTreeMap<String, usize>, _lessons: &[String]) -> Result<Planned, String> {
    let (done, todo) = plan::complete(goal, reads);
    let focus = goal_courses(goal)
        .iter()
        .find_map(|c| plan::next_stage(c, reads).map(|stage| json!({ "course": c, "stage": stage })))
        .unwrap_or(Value::Null)
        .to_string();
    let material = plan::next_material_item(goal, reads, &State::load().acquire_tries).is_some();
    let (decision, reason) = if done && !material {
        ("pause", "every stage of every course is done or closed".to_string())
    } else {
        ("act", format!("{} stage(s) still to do. Next: {}", todo.len(), todo.first().cloned().unwrap_or_default()))
    };
    let list = todo.iter().map(|t| format!("- {t}")).collect::<Vec<_>>().join("\n");
    let _ = fs::write("knowledge/session-plan.md", format!("# Session plan\n\nDecision: {decision}\nReason: {reason}\nFocus: {focus}\n\nTo do:\n{list}\n"));
    Ok(Planned { decision: decision.to_string(), reason, focus, question: String::new() })
}

/// True when the last planning step decided to pause. The background runner rests without counting it as stuck.
pub fn paused() -> bool {
    State::load().decision == "pause"
}

/// What the agent has read so far, and the question it is waiting on (empty when none). Used by the background runner.
pub fn progress() -> (BTreeMap<String, usize>, String) {
    let s = State::load();
    (s.reads, s.waiting)
}

pub fn run(goal: &str, start_url: &str, max_steps: usize) -> Result<(), String> {
    let stamp = now_stamp();
    trace::start(&stamp);
    trace::event("config", json!({ "goal": goal, "start_url": start_url, "max_steps": max_steps }));
    // The run never crashes: a failed step is retried from the saved position, after a wait that grows each time.
    let mut result = Ok(());
    for attempt in 1..=MAX_ATTEMPTS {
        result = run_steps(goal, start_url, max_steps);
        match &result {
            Ok(()) => break,
            Err(e) => {
                log(&format!("step failed (attempt {attempt} of {MAX_ATTEMPTS}): {e}. Retrying from the saved position."))?;
                if attempt < MAX_ATTEMPTS {
                    // The failed attempt left its browser open; a new attempt cannot start while it is.
                    ff::close_automation();
                    sleep(Duration::from_secs(30 * attempt as u64));
                }
            }
        }
    }
    if result.is_err() {
        log("stopped after repeated failures. The browser is left open for you.")?;
        result = Ok(());
    }
    write_progress(goal);
    if ff::left_open() {
        let _ = log("The browser is left open. Take over in the Firefox window, then start the agent again.");
    }
    if let Err(e) = &result {
        let _ = log(&format!("run stopped with an error: {e}"));
        trace::event("error", json!({ "message": e }));
    }
    // What the agent learns is measured, not opinion: every outcome the code judged is in the database (`studybot learned`).
    let stop = match &result {
        Ok(()) => "the run ended normally".to_string(),
        Err(e) => e.clone(),
    };
    let _ = log(&format!("outcomes recorded so far: {} (run `studybot learned` to see what worked)", crate::db::outcome_count()));
    trace::event("run_end", json!({ "stop": stop }));
    result
}

fn learn(text: &str) {
    let _ = memory::add(text, &now_stamp());
}

fn now_stamp() -> String {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs().to_string())
        .unwrap_or_default()
}

fn run_steps(goal: &str, start_url: &str, max_steps: usize) -> Result<(), String> {
    let key = String::new(); // embeddings are off: only DeepSeek and Jev are used
    let downloads = absolute(DOWNLOADS)?;
    fs::create_dir_all(&downloads).map_err(|e| e.to_string())?;
    fs::create_dir_all(COURSES).map_err(|e| e.to_string())?;
    // Before the browser opens, the agent plans: it reads the plan and what is saved, and decides whether to act now.
    let mut state = State::load();
    // A videos stage closed by earlier failures is tried again on every start while lectures are still to play. This comes
    // before the plan is read, or the closed stage would make the plan say there is nothing to do.
    for course in goal_courses(goal) {
        if crate::db::lecture_counts(&course).1 > 0 {
            let _ = plan::reopen(&course, "videos");
            state.video_fails.remove(&course);
        }
    }
    let planned = session_plan(goal, &state.reads, &memory::top())?;
    log(&format!("session plan: {} - {}", planned.decision, planned.reason))?;
    state.decision = planned.decision.clone();
    state.save()?;
    if planned.decision == "pause" {
        ff::keep_open(false);
        log("paused: nothing useful to do right now. The browser stays closed.")?;
        return Ok(());
    }
    if planned.decision == "ask" {
        ff::keep_open(false);
        log(&format!("asked you: {}", planned.question))?;
        state.waiting = planned.question.clone();
        state.save()?;
        return Ok(());
    }

    let session = Session::start_with(false, Some(downloads.to_str().ok_or("download path is not UTF-8")?))?;
    ff::keep_open(true);
    // Resume where the run stopped, unless that page belongs to a course outside the goal (the run once wandered onto one).
    let resume_url = if state.last_url.is_empty() || off_goal(&state.last_url) { start_url.to_string() } else { state.last_url.clone() };
    // An expired login sends the browser to the Microsoft sign-in page, which can fail to load and make `goto` fail. That is not
    // a crash: the student signs in in this window, and the agent carries on from here.
    if let Err(e) = session.goto(&resume_url) {
        if !is_login(&session.current_url().unwrap_or_default()) {
            return Err(e);
        }
        println!("The portal asked for a login and its sign-in page did not finish loading. Reload it in the browser window if it shows an error.");
    }
    settle(&session);
    // First run, or an expired login: the student logs in in this window and the agent carries on from here.
    if crate::login::wait_for_login(&session)? {
        session.goto(&resume_url)?;
        settle(&session);
    }

    // prompts/agent.md is the editable prompt; the built-in copy is only a fallback if the file is missing.
    crate::db::sync_notes(&goal_courses(goal));
    let system = fs::read_to_string("prompts/agent.md").unwrap_or_else(|_| SYSTEM.to_string());
    let mut history = state.history.clone();
    let mut clicks = state.clicks.clone();
    let mut feedback = String::new();
    if !state.waiting.is_empty() {
        feedback = format!("You asked the student: {}. The student's reply is the goal text: {goal}", state.waiting);
        log(&format!("answer received from the student: {goal}"))?;
        state.waiting.clear();
        state.save()?;
    }
    let mut seen_files = String::new(); // text the agent has read from saved files this run
    // Sentences the agent has read this run, numbered. A note cites a number, and the code copies that sentence.
    let mut sentences: Vec<String> = Vec::new();
    let resumed = state.step > 0;
    let first = state.step + 1;
    if resumed {
        log(&format!("resuming at step {first} on {resume_url}"))?;
    }
    let mut empty_pages = 0usize;
    let mut notes_failures = 0usize;
    // The model's last browser action (page kind, action), judged on the next step by whether the page changed.
    let mut last_action: Option<(String, String)> = None;
    let mut from_model;
    // Model decisions rejected in a row, and questions to the student refused so far this run.
    let (mut ungrounded, mut asks_refused) = (0usize, 0usize);
    // The tick pass (outline and folders) runs first thing, and again when the note queue is empty and new notes were made.
    let (mut need_pass, mut first_pass) = (true, true);
    // The page as it looked right after the last browser action, to tell whether that action changed anything.
    let mut acted: Option<String> = None;
    // The outline item the walk opened on this step, so a lecture that gives up is marked done on the item itself.
    let mut driver_href: Option<String> = None;
    for step in first..first + max_steps {
        let step_started = std::time::Instant::now();
        if need_pass && (first_pass || plan::next_read_file(goal, &state.reads).is_none()) {
            (need_pass, first_pass) = (false, false);
            for title in crate::sync::tick_pass(&session, &goal_courses(goal), &state.reads, &mut state.marked) {
                log(&format!("marked complete in Blackboard: {title}"))?;
            }
            state.save()?;
            session.goto(start_url)?;
            settle(&session);
            continue;
        }
        // Every step starts on the page itself. Embedded tools (such as lecture galleries) live in frames, so when the page
        // shows no controls, the frames are read one by one, and the first frame with controls becomes the page for this step.
        session.switch_frame(None)?;
        for _ in 0..3 {
            session.script(SCROLL_BOTTOM_JS)?;
            sleep(Duration::from_millis(900));
        }
        let mut page = session.script(SNAPSHOT_JS)?;
        let mut url = session.current_url()?;
        // Items whose own text the agent has read get their progress mark ticked in Blackboard: the circle in the course
        // content list, or in the Contents panel beside an open file.
        if let Some(course_here) = goal_course_at(&url) {
            for title in crate::sync::mark_finished(&session, &course_here, &state.reads, &mut state.marked) {
                log(&format!("marked complete in Blackboard: {title} ({course_here})"))?;
            }
        }
        // Embedded tools (lecture galleries) live in frames. Compare the page with every frame, and use the frame that
        // shows the most controls. A frame still showing "Loading" gets a few seconds to finish.
        let mut best_count = page["controls"].as_array().map(|c| c.len()).unwrap_or(0);
        let mut best: Option<(u32, Value)> = None;
        let frames = session.script("return document.querySelectorAll('iframe').length;")?.as_u64().unwrap_or(0);
        for idx in 0..frames {
            session.switch_frame(Some(idx as u32))?;
            let mut inside = session.script(SNAPSHOT_JS)?;
            for _ in 0..3 {
                if !inside["text"].as_str().unwrap_or("").contains("Loading") {
                    break;
                }
                sleep(Duration::from_secs(3));
                inside = session.script(SNAPSHOT_JS)?;
            }
            let count = inside["controls"].as_array().map(|c| c.len()).unwrap_or(0);
            if count > best_count {
                best_count = count;
                best = Some((idx as u32, inside));
            }
            session.switch_frame(None)?;
        }
        if let Some((idx, inside)) = best {
            session.switch_frame(Some(idx))?;
            page = inside;
            log(&format!("entered embedded frame {idx} ({best_count} controls)"))?;
        }
        // A file or document viewer shows no text of its own, so it is not a sign that the site is down.
        let viewer = url.contains("/file/") || url.contains("/document/");
        if page_is_empty(&page) && !viewer {
            empty_pages += 1;
            if empty_pages > EMPTY_LIMIT {
                log("stopped: the page stayed empty. Please check the site in the browser, then start again.")?;
                return Ok(());
            }
            log(&format!("page is empty, waiting ({empty_pages}/{EMPTY_LIMIT}) on {url}"))?;
            sleep(Duration::from_secs(10));
            settle(&session);
            page = session.script(SNAPSHOT_JS)?;
            url = session.current_url()?;
        } else {
            empty_pages = 0;
        }
        if is_login(&url) {
            // The login expired mid-run: wait for the student to log in again in this window, then carry on.
            crate::login::wait_for_login(&session)?;
            session.goto(start_url)?;
            settle(&session);
            continue;
        }
        // Anything Firefox left in the downloads folder belongs to the current course.
        let swept = collect_downloads(&key, &downloads, &state.course)?;
        if !swept.is_empty() {
            feedback = format!("Saved to the course folder: {}. Read them with read_file.", swept.join(", "));
            // The file came from the item whose page the agent is on: remember it, so that item can be ticked later.
            // Items inside folders are not on the outline, so the page's own title names the item then.
            let here = url.split('?').next().unwrap_or("");
            let title = match plan::outline(&state.course).into_iter().find(|i| i.href.split('?').next().unwrap_or("") == here) {
                Some(item) => Some(item.title),
                None => page["title"].as_str().map(|t| t.trim().to_string()).filter(|t| !t.is_empty()),
            };
            if let Some(title) = title {
                for file in &swept {
                    crate::db::item_text_add(&state.course, &title, here, file);
                }
            }
        }

        // On a course outline, record its items once; when the agent is on an item, mark that item visited.
        // The course comes from the page address, not from what the agent believes: a wrong guess once filed another course's
        // items under this one.
        let outline_course = goal_course_at(&url).unwrap_or_else(|| state.course.clone());
        if !outline_course.is_empty() {
            let here = url.split('?').next().unwrap_or("").to_string();
            if url.contains("/outline") {
                let found = session.script(OUTLINE_JS)?;
                let mut items = plan::outline(&outline_course);
                for f in found.as_array().cloned().unwrap_or_default() {
                    let href = f["href"].as_str().unwrap_or("").to_string();
                    let title = f["title"].as_str().unwrap_or("").to_string();
                    let status = f["status"].as_str().unwrap_or("").to_string();
                    crate::db::item(&outline_course, &href, &title, &status, status == "Completed");
                    match items.iter_mut().find(|i| i.href == href) {
                        // The portal's mark is the truth: a Completed item is covered, so the walk leaves it alone.
                        Some(i) => {
                            i.visited |= status == "Completed";
                            i.status = status;
                        }
                        None => {
                            let skip = OFF_TOPIC.iter().any(|w| title.to_lowercase().contains(w));
                            items.push(plan::Item { title, href, visited: status == "Completed", skip, status });
                        }
                    }
                }
                plan::save_outline(&outline_course, &items)?;
            }
            let mut items = plan::outline(&outline_course);
            let mut changed = false;
            for i in items.iter_mut() {
                if !i.visited && i.href.split('?').next().unwrap_or("") == here {
                    i.visited = true;
                    changed = true;
                }
            }
            if changed {
                plan::save_outline(&outline_course, &items)?;
            }
        }

        // Did the last browser action change the page? The agent is told, so it does not repeat a dead control.
        let fingerprint = format!(
            "{url}|{}|{}",
            page["text"].as_str().map(|t| t.len()).unwrap_or(0),
            page["controls"].as_array().map(|c| c.len()).unwrap_or(0)
        );
        if let Some(before) = acted.take() {
            if let Some((kind, desc)) = last_action.take() {
                crate::db::outcome("model_action", &kind, &desc, before != fingerprint, "page changed");
            }
            let note = if before == fingerprint {
                "Your last action did not change the page. Try another control, scroll, or go somewhere else.\n"
            } else {
                "Your last action changed the page.\n"
            };
            feedback.insert_str(0, note);
        }
        state.step = step - 1;
        state.last_url = url.clone();
        if !state.visited.contains(&url) {
            state.visited.push(url.clone());
        }
        state.history = history.clone();
        state.clicks = clicks.clone();
        state.save()?;
        if page_is_empty(&page) {
            feedback = "This page is still empty after reloading. Wait, or go to the courses list with goto https://bb.uhasselt.be/ultra/course.".into();
        }

        let step_feedback = std::mem::take(&mut feedback);
        if !step_feedback.is_empty() {
            trace::event("feedback", json!({ "step": step, "text": trace::cut(&step_feedback) }));
        }

        // The mission driver: while a course still has outline items to walk or lecture videos to watch, the code opens
        // the next item and watches it. The model is not asked for those steps.
        // Finished items still unticked in Blackboard come first: open the page that shows the item's circle (the hook at the
        // top of the next step ticks it).
        let mark_next = plan::next_unticked(goal, &state.reads, &state.marked, &state.mark_tries);
        // The job is notes and ticks. Notes come next, then the walk and lectures that only bring in more material for notes.
        let driver_read = if mark_next.is_none() { plan::next_read_file(goal, &state.reads) } else { None };
        let driver = if mark_next.is_none() && driver_read.is_none() { plan::next_driver_item(goal, &state.reads) } else { None };
        // Saved texts of a course at the read stage are read by the code, one by one, without asking the model.
        // (saved texts without notes were chosen above)
        // A page of a course outside the goal is left by the code: back to the next goal course's own outline page.
        let home = if driver.is_none() && driver_read.is_none() && mark_next.is_none() { off_goal_home(&url, goal, &state.reads) } else { None };
        // An item that still has no material: the code opens its page, then the model gets its text (3 steps at most).
        let material = if driver.is_none() && driver_read.is_none() && mark_next.is_none() && home.is_none() {
            plan::next_material_item(goal, &state.reads, &state.acquire_tries)
        } else {
            None
        };
        let material_goto = material.as_ref().and_then(|(_, item)| {
            (url.split('?').next().unwrap_or("") != item.href.split('?').next().unwrap_or("")).then(|| item.href.clone())
        });
        let driver_active = driver.is_some() || driver_read.is_some() || home.is_some() || mark_next.is_some() || material_goto.is_some();
        driver_href = driver.as_ref().map(|(_, _, item)| item.href.clone());
        from_model = false;
        let a = if let Some((course_name, href, title)) = mark_next {
            state.course = course_name.clone();
            let here = url.split('?').next().unwrap_or("").to_string();
            if here != href.split('?').next().unwrap_or("") {
                json!({ "action": "goto", "url": href, "thought": format!("Open the page where '{title}' is ticked as done.") })
            } else {
                // Already here: the hook ticked it if its circle is on this page. If not, this counts as one try.
                state.mark_tries.push(format!("{course_name}|{title}"));
                json!({ "action": "wait", "amount": 1, "thought": format!("'{title}' is not ticked on this page yet.") })
            }
        } else if let Some((course_name, stage, item)) = driver {
            state.course = course_name.clone();
            let here = url.split('?').next().unwrap_or("").to_string();
            let target = item.href.split('?').next().unwrap_or("").to_string();
            if here != target {
                json!({ "action": "goto", "url": item.href, "thought": format!("Open {} ({} stage of {}).", item.title, stage, course_name) })
            } else {
                plan::mark_visited(&course_name, &item.href)?;
                if stage == "videos" {
                    let mut v = json!({ "action": "video", "thought": format!("Watch the lecture {}.", item.title) });
                    if item.status == "gallery" {
                        v["url"] = json!(item.href);
                    }
                    v
                } else {
                    json!({ "action": "wait", "amount": 1, "thought": format!("Walked {}.", item.title) })
                }
            }
        } else if let Some(home) = home {
            json!({ "action": "goto", "url": home, "thought": "This page belongs to a course outside the goal. Going back to the next goal course." })
        } else if let Some(href) = material_goto {
            json!({ "action": "goto", "url": href, "thought": "Open the item whose material is still missing." })
        } else if let Some((read_course, read_file)) = driver_read {
            // Notes are written by code from the saved text, one text at a time, not by the model reading it a part at a time.
            state.course = read_course.clone();
            match crate::note_pipeline::write_notes(&read_course, &read_file) {
                Ok(n) => {
                    notes_failures = 0;
                    if n > 0 {
                        need_pass = true;
                    }
                    log(&format!("notes from {read_file}: {n} written ({read_course})"))?;
                    crate::db::outcome("notes", "text", "pipeline", n > 0, &read_file);
                }
                Err(e) => {
                    notes_failures += 1;
                    log(&format!("could not write notes from {read_file}: {e} (try {notes_failures} of 3)"))?;
                    crate::db::outcome("notes", "text", "pipeline", false, &e);
                    if notes_failures >= 3 {
                        notes_failures = 0;
                        crate::db::text_mark(&read_course, &read_file, 0); // give up on this text so the run moves on
                    } else {
                        sleep(Duration::from_secs(20));
                    }
                }
            }
            state.save()?;
            continue;
        } else {
            // The prompt is built only when the model is asked: code-driven steps never need it.
        let recent: Vec<&String> = history.iter().rev().take(8).collect();
        // The model's job is narrow, so it gets only what it needs: the task, the page, and what just happened.
        let task = match &material {
            Some((course_name, item)) => {
                state.course = course_name.clone();
                state.acquire_tries.push(format!("{course_name}|{}", item.title));
                json!({ "course": course_name, "item": item.title, "page": item.href,
                        "what": "Get this item's text saved: read_page if the page shows its text, otherwise download it. You have 3 steps for this item." })
            }
            None => json!({ "what": "Nothing is left to get. Reply with the action done." }),
        };
        let user = json!({
            "task": task, "goal": goal, "step": step, "current_course": state.course,
            "recent_actions": recent, "feedback": step_feedback,
            "lessons_learned": memory::top(), "evidence": evidence_for(page_kind(&url)), "page": page
        }).to_string();
            from_model = true;
            // The model thinks before it answers (reasoning on), then its decision is checked against the page.
            let reply = llm::complete_think_retry(&system, &user)?;
            trace::event("model", json!({
                "step": step, "prompt_chars": user.len(), "reply": trace::cut(&reply),
                "ms": step_started.elapsed().as_millis() as u64
            }));
            match jev::json_from(&reply) {
                Ok(v) if v["action"] == "ask_user" && asks_refused < 2 => {
                    asks_refused += 1;
                    feedback = "Do not ask the student yet. The course names are in the goal, and the plan and course_context say what is next. Think again, decide it yourself, and act on what you can see.".into();
                    log(&feedback)?;
                    continue;
                }
                Ok(v) => {
                    let mut known: Vec<String> = state.visited.clone();
                    known.extend(crate::db::course_outlines().into_iter().map(|(_, o)| o));
                    known.extend([start_url.to_string(), crate::COURSES_URL.to_string()]);
                    // The page must back the decision, and the record must not show it has only ever failed here.
                    let verdict = validate_action(&v, &page, &known).and_then(|_| {
                        let desc = action_desc(&v);
                        let (ok, total) = crate::db::track_record("model_action", page_kind(&url), &desc);
                        if total >= 3 && ok == 0 {
                            Err(format!("`{desc}` has failed {total} of {total} times on this kind of page. Do something different."))
                        } else {
                            Ok(())
                        }
                    });
                    match verdict {
                        Ok(()) => {
                            ungrounded = 0;
                            v
                        }
                        Err(why) => {
                            crate::db::outcome("gate", page_kind(&url), &action_desc(&v), false, &why);
                            ungrounded += 1;
                            feedback = format!("Rejected before acting: {why}");
                            log(&feedback)?;
                            if ungrounded < 3 {
                                continue;
                            }
                            // Three decisions in a row were not grounded in the page: do nothing this step, then look again.
                            ungrounded = 0;
                            json!({ "action": "wait", "amount": 3, "thought": "Three decisions in a row were not grounded in the page; waiting, then looking again." })
                        }
                    }
                }
                Err(e) => {
                    feedback = format!("Your reply was not valid JSON ({e}). Reply again with exactly one JSON object.");
                    log(&feedback)?;
                    continue;
                }
            }
        };
        let action = a["action"].as_str().unwrap_or("").to_string();
        let thought = a["thought"].as_str().unwrap_or("");
        if let Some(c) = a["course"].as_str().filter(|c| !c.is_empty()) {
            state.course = c.to_string();
        }
        // The page decides which course it belongs to, so files are never filed under the wrong course.
        if let Some(c) = course_on_page(goal, page["title"].as_str().unwrap_or(""), page["text"].as_str().unwrap_or("")) {
            state.course = c;
        }
        let course = state.course.clone();
        // A course that makes no progress for many steps has its next stage closed, so the run moves on.
        let sig = plan::signature(&course, &state.reads);
        let entry = state.stall.entry(course.clone()).or_insert((String::new(), 0));
        if entry.0 == sig {
            entry.1 += 1;
        } else {
            *entry = (sig, 0);
        }
        if entry.1 >= STALL_STEPS {
            if let Some(stage) = plan::next_stage(&course, &state.reads) {
                plan::fail(&course, stage, "no progress for many steps")?;
                log(&format!("closed {stage} for {course}: no progress for {STALL_STEPS} steps"))?;
            }
            entry.1 = 0;
        }
        trace::event("action", json!({
            "step": step, "url": url, "title": page["title"], "controls": page["controls"].as_array().map(|c| c.len()),
            "text_chars": page["text"].as_str().map(|t| t.chars().count()), "action": action, "index": a["index"],
            "target_url": a["url"], "file": a["file"], "course": course, "thought": trace::cut(thought),
            "assessment_risk": a["assessment_risk"]
        }));
        log(&format!("step {step} | {url} | {action} {} | {thought}", a["index"]))?;
        history.push(format!("step {step} | {action} {} | {thought}", a["index"]));
        if matches!(action.as_str(), "click" | "download" | "dblclick" | "goto" | "back" | "scroll" | "press" | "select" | "hover") {
            acted = Some(fingerprint.clone());
            if from_model {
                last_action = Some((page_kind(&url).to_string(), action_desc(&a)));
            }
        }

        // Loop guard for every action type: the same action on the same target, again and again, is blocked.
        let sig = format!("{action}|{}|{}|{}", a["index"], a["file"], a["url"]);
        let same_in_a_row = state.sigs.iter().rev().take_while(|s| **s == sig).count();
        if same_in_a_row >= REPEAT_BLOCK - 1 {
            state.blocked += 1;
            trace::event("blocked", json!({ "step": step, "action": action, "signature": sig }));
            // The code's own video step repeating means the lecture cannot be reached from this page. Close the videos
            // stage for this course now, so the run moves on instead of blocking the same step until it stops.
            if action == "video" && !course.is_empty() {
                plan::fail(&course, "videos", "the lecture page showed no player again and again")?;
                log(&format!("closed videos for {course}: the same video step repeated with no player"))?;
            }
            feedback = format!(
                "Blocked: you repeated `{action}` on the same target {REPEAT_BLOCK} times and nothing changed. \
                 Do something different now: the next file in saved_files that is not finished, a note from text you already read, \
                 or the next course on the courses page."
            );
            log(&feedback)?;
            learn(&format!("Repeating `{action}` on the same target does not change the page. Pick a different control or a different action."));
            if state.blocked >= BLOCK_LIMIT {
                log("stopped: stuck in a loop. Your help is needed.")?;
                return Ok(());
            }
            continue;
        }
        state.blocked = 0;
        state.sigs.push(sig);
        if state.sigs.len() > 12 {
            state.sigs.remove(0);
        }

        // Pace the actions, and refuse anything the goal does not need.
        if matches!(action.as_str(), "click" | "download" | "video" | "goto" | "back" | "type") {
            sleep(ACTION_PAUSE);
        }
        let target_text = a["index"]
            .as_u64()
            .and_then(|i| page["controls"][i as usize]["text"].as_str().map(str::to_lowercase))
            .unwrap_or_default();
        if matches!(action.as_str(), "click" | "dblclick" | "download" | "select" | "hover") && target_text.starts_with("status for ") {
            feedback = "Blocked: progress marks are ticked by the system only. A second click would undo a tick. Do not click them.".into();
            log(&feedback)?;
            continue;
        }
        if matches!(action.as_str(), "click" | "download" | "type") && OFF_TOPIC.iter().any(|w| target_text.contains(w)) {
            feedback = format!(
                "Blocked: that control is outside the study material (\"{}\"). Choose a study item instead.",
                target_text.chars().take(60).collect::<String>()
            );
            log(&feedback)?;
            continue;
        }
        if action == "goto" && !driver_active {
            let recent_gotos = state.sigs.iter().rev().take(10).filter(|s| s.starts_with("goto|")).count();
            if recent_gotos > GOTO_LIMIT {
                feedback = "Too many page loads recently. Use a control on the current page, or wait.".into();
                log(&feedback)?;
                continue;
            }
        }

        // Jev judges each page-changing action against the plan before it runs. If Jev cannot be reached, the run goes on.
        if !driver_active && matches!(action.as_str(), "click" | "download" | "dblclick" | "video" | "read_page" | "save_note" | "goto") {
            let context = json!({
                "goal": goal,
                "course": course,
                "plan": plan::plan_json(goal, &state.reads),
                "recent_actions": history.iter().rev().take(8).collect::<Vec<_>>(),
                "proposed": { "action": action, "target_text": target_text, "page_title": page["title"], "reason": thought }
            });
            let question = [jev::Question {
                name: "progress",
                ask: "Does this action move the study plan forward? Yes only if it reaches or studies the course material, or writes its notes.",
                yes: "Moves the plan forward",
                no: "Off-topic or wastes steps",
            }];
            match jev::native_ask(&context, &question) {
                Ok(p) => {
                    let progress = p.get("progress").copied().unwrap_or(1.0);
                    trace::event("jev_progress", json!({ "step": step, "action": action, "progress": progress }));
                    if progress < PROGRESS_MIN {
                        feedback = format!("Jev judged that this {action} does not move the plan forward. Choose the next stage's action instead.");
                        log(&feedback)?;
                        continue;
                    }
                }
                Err(e) => log(&format!("jev check skipped: {e}"))?,
            }
        }

        match action.as_str() {
            "click" | "download" => {
                let risk = a["assessment_risk"].as_f64().unwrap_or(0.0);
                if risk >= ASSESSMENT_STOP {
                    log(&format!("stopped: Jev rated this as an assessment step (risk {risk:.2}). Your decision needed."))?;
                    return Ok(());
                }
                let control = format!("{url}#{}", a["index"]);
                let repeats = clicks.iter().rev().take(6).filter(|c| **c == control).count();
                if repeats >= REPEAT_LIMIT {
                    feedback = format!("You already clicked control {} on this page {repeats} times with no new result. Choose a different action.", a["index"]);
                    log(&feedback)?;
                    continue;
                }
                clicks.push(control);
                session.script_args(SCROLL_INTO_VIEW_JS, vec![a["index"].clone()])?;
                session.script_args(CLICK_JS, vec![a["index"].clone()])?;
                settle(&session);
                if action == "download" {
                    sleep(Duration::from_secs(2));
                    let saved = collect_downloads(&key, &downloads, &course)?;
                    feedback = if saved.is_empty() {
                        "No file was downloaded by that action. Try another control.".into()
                    } else {
                        auto_read(&mut state, &mut seen_files, &course, &saved)
                    };
                }
            }
            "read_file" if !driver_active && reading_streak(&history) >= READ_STREAK_LIMIT => {
                feedback = format!(
                    "You have read or noted for {READ_STREAK_LIMIT} steps in a row without using the browser. Your next action must be on the course pages: click a file or lecture, scroll, or go to another course."
                );
                log(&feedback)?;
                continue;
            }
            "read_file" => {
                let file_arg = a["file"].as_str().unwrap_or("");
                let (file_course, file) = match file_arg.split_once('/') {
                    Some((c, f)) => (c.to_string(), f.to_string()),
                    None => (course.clone(), file_arg.to_string()),
                };
                let offset = a["offset"].as_u64().unwrap_or(0) as usize;
                // The file's own course decides where its notes go and which text checks the quotes.
                let file_course = text_course(&file, &file_course);
                state.course = file_course.clone();
                let key = format!("{file_course}/{file}");
                // Only a file that has readable text counts as read. The read limit is checked after that.
                let mut fallback = false;
                let total_text = match fs::read_to_string(text_path(&file_course, &file)) {
                    Ok(t) => t,
                    Err(_) => {
                        // No saved text for this file: learn from the page the agent is on, and save it as course text.
                        let page_text = session.script(PAGE_TEXT_JS)?.as_str().unwrap_or("").to_string();
                        if page_text.trim().chars().count() < 40 {
                            feedback = format!("{file} has no saved text, and this page has no readable text either. Move to another item.");
                            log(&feedback)?;
                            continue;
                        }
                        let texts = plan::course_folder(&file_course).join("text");
                        fs::create_dir_all(&texts).map_err(|e| e.to_string())?;
                        fs::write(texts.join("page-fallback.txt"), &page_text).map_err(|e| e.to_string())?;
                        fallback = true;
                        page_text
                    }
                };
                // The read count is saved across restarts but the citable sentences are not. With none in memory, a note
                // could never be written, so the limit only applies once there is something to cite.
                if state.reads.get(&key).copied().unwrap_or(0) >= MAX_CHUNKS_PER_FILE && !sentences.is_empty() {
                    feedback = format!("You have already read {MAX_CHUNKS_PER_FILE} parts of {file}. Write the notes you can from it, then move on.");
                    log(&feedback)?;
                    continue;
                }
                *state.reads.entry(key).or_insert(0) += 1;
                let total = total_text.chars().count();
                let chunk: String = total_text.chars().skip(offset).take(CHUNK).collect();
                seen_files.push_str(&chunk);
                let mut listed = String::new();
                for sentence in split_sentences(&chunk) {
                    listed.push_str(&format!("[{}] {}\n", sentences.len(), sentence));
                    sentences.push(sentence);
                }
                let note = if fallback { "This file has no saved text, so this is the text of the page you are on. " } else { "" };
                feedback = format!("{note}Text of {file} from character {offset} (total {total}). Sentences you can cite by number:\n{listed}");
                feedback.push_str(&if offset + CHUNK < total {
                    format!("More text: read_file again with offset {}.", offset + CHUNK)
                } else {
                    "That is the end of the file.".to_string()
                });
            }
            "save_note" => {
                if a["quote_id"].as_u64().is_none() {
                    feedback = "A note must cite a sentence by its number (quote_id) from citable_sentences. Pick the number of a sentence that supports the note.".into();
                    log(&feedback)?;
                    continue;
                }
                // A cited sentence number is copied by the code, so the quote cannot be invented.
                let quote_owned: String = match a["quote_id"].as_u64().and_then(|i| sentences.get(i as usize)) {
                    Some(sentence) => sentence.clone(),
                    None => a["quote"].as_str().unwrap_or("").to_string(),
                };
                let quote = quote_owned.as_str();
                // The note belongs to the course whose saved text holds the quote, even when the agent's current course
                // is another one (it may have read a file from a different course).
                let owner = std::iter::once(course.clone()).chain(goal_courses(goal)).find(|c| grounded(quote, "", &course_text(c)));
                if quote.chars().count() < 20 {
                    feedback = "The quote is too short. Copy a full sentence from the text you read.".into();
                } else if owner.is_none() {
                    state.quote_rejects += 1;
                    learn("A note quote must be copied word for word from text the agent has read; paraphrases get rejected.");
                    if state.quote_rejects >= 3 {
                        state.quote_rejects = 0;
                        feedback = "Three quotes in a row were not in the text you read. Do not write this note now. Move to another file or another course item.".into();
                    } else {
                        feedback = "That quote is not in the text you have read. Cite a sentence by its number (quote_id) from the list shown when you read the text.".to_string();
                    }
                } else {
                    state.quote_rejects = 0;
                    let note_course = owner.as_deref().unwrap_or(&course);
                    let (note_title, markdown) = (a["title"].as_str().unwrap_or("note"), a["markdown"].as_str().unwrap_or(""));
                    if let Some((old_title, old_path)) = crate::db::similar_note(note_course, note_title, quote, markdown) {
                        feedback = format!("Not saved: this repeats the note \"{old_title}\" ({old_path}). Write a note on a different topic from the text, or move on to the next item.");
                        log(&feedback)?;
                        continue;
                    }
                    let path = save_note(note_course, note_title, &url, quote, markdown)?;
                    let _ = crate::db::note_add(note_course, note_title, &path, quote, &fs::read_to_string(&path).unwrap_or_default());
                    if let Err(e) = vector::index_file(&key, Path::new(&path)) {
                        log(&format!("indexing {path} failed: {e}"))?;
                    }
                    crate::notify::file(&format!("📝 New note · {} · {}", owner.as_deref().unwrap_or(&course), a["title"].as_str().unwrap_or("note")), Path::new(&path));
                    feedback = format!("Note saved: {path}");
                }
            }
            "type" => {
                session.script_args(TYPE_JS, vec![a["index"].clone(), a["text"].clone()])?;
                settle(&session);
            }
            "read_page" => {
                // A slide or document shown in the browser: save its text as course material, then read it.
                let collected = session.script(PAGE_TEXT_JS)?.as_str().unwrap_or("").to_string();
                // Select everything, as Ctrl+A does, and keep the selection when it holds more text.
                let selected = session.script(SELECT_ALL_JS)?.as_str().unwrap_or("").to_string();
                let text = if selected.chars().count() > collected.chars().count() { selected } else { collected };
                // Menu and navigation text alone (a course outline with no material) must not become a note source.
                if text.trim().chars().count() < MIN_PAGE_TEXT {
                    feedback = "This page has no readable text. Open the slide or document another way, or move on.".into();
                } else {
                    let title_slug = slug(page["title"].as_str().unwrap_or(""));
                    let address = slug(&url);
                    let address_tail: String = address.chars().rev().take(16).collect::<Vec<_>>().into_iter().rev().collect();
                    let name = format!("{}-{}.page", if title_slug.is_empty() { "page".to_string() } else { title_slug }, address_tail);
                    let files = PathBuf::from(COURSES).join(slug(&course)).join("files");
                    let texts = PathBuf::from(COURSES).join(slug(&course)).join("text");
                    fs::create_dir_all(&files).map_err(|e| e.to_string())?;
                    fs::create_dir_all(&texts).map_err(|e| e.to_string())?;
                    fs::write(files.join(&name), &text).map_err(|e| e.to_string())?;
                    fs::write(texts.join(format!("{name}.txt")), &text).map_err(|e| e.to_string())?;
                    log(&format!("saved page text: {name}"))?;
                    // The text belongs to the item whose page this is, so the item can be ticked once it has notes.
                    // Items inside folders are not on the outline: the page's own title names the item then.
                    let here = url.split('?').next().unwrap_or("");
                    let title = match plan::outline(&course).into_iter().find(|i| i.href.split('?').next().unwrap_or("") == here) {
                        Some(item) => Some(item.title),
                        None => page["title"].as_str().map(|t| t.trim().to_string()).filter(|t| !t.is_empty()),
                    };
                    if let Some(title) = title {
                        crate::db::item_text_add(&course, &title, here, &name);
                    }
                    feedback = auto_read(&mut state, &mut seen_files, &course, &[name]);
                }
            }
            "select_text" => {
                // The text of one control, selected and saved as course material, then read like any file.
                let text = session.script_args(SELECT_TEXT_JS, vec![a["index"].clone()])?.as_str().unwrap_or("").to_string();
                if text.trim().chars().count() < 40 {
                    feedback = "That control has too little text to save. Pick a control that holds the study text.".into();
                } else {
                    let name = format!("{}-{}.selected", slug(course.as_str()), slug(&text).chars().take(24).collect::<String>());
                    let files = PathBuf::from(COURSES).join(slug(&course)).join("files");
                    let texts = PathBuf::from(COURSES).join(slug(&course)).join("text");
                    fs::create_dir_all(&files).map_err(|e| e.to_string())?;
                    fs::create_dir_all(&texts).map_err(|e| e.to_string())?;
                    fs::write(files.join(&name), &text).map_err(|e| e.to_string())?;
                    fs::write(texts.join(format!("{name}.txt")), &text).map_err(|e| e.to_string())?;
                    log(&format!("saved selected text: {name}"))?;
                    feedback = auto_read(&mut state, &mut seen_files, &course, &[name]);
                }
            }
            "press" => {
                session.script_args(PRESS_JS, vec![json!(a["key"].as_str().unwrap_or("Enter"))])?;
                settle(&session);
            }
            "select" => {
                let option = if a["value"].is_string() { a["value"].clone() } else { a["text"].clone() };
                session.script_args(SELECT_JS, vec![a["index"].clone(), option])?;
                settle(&session);
            }
            "hover" => {
                session.script_args(HOVER_JS, vec![a["index"].clone()])?;
                sleep(Duration::from_millis(800));
            }
            "dblclick" => {
                let risk = a["assessment_risk"].as_f64().unwrap_or(0.0);
                if risk >= ASSESSMENT_STOP {
                    feedback = "Blocked: Jev rated that double-click as an assessment step.".into();
                    log(&feedback)?;
                    continue;
                }
                session.script_args(DBLCLICK_JS, vec![a["index"].clone()])?;
                settle(&session);
            }
            "wait" => {
                let secs = a["amount"].as_u64().unwrap_or(5).min(30);
                sleep(Duration::from_secs(secs));
            }
            "scroll" => {
                let amount = a["amount"].as_i64().unwrap_or(800).clamp(-3000, 3000);
                session.script_args(SCROLL_JS, vec![json!(amount)])?;
                sleep(Duration::from_millis(1200));
            }
            "goto" => {
                session.goto(a["url"].as_str().ok_or("goto without url")?)?;
                settle(&session);
            }
            "back" => {
                session.back()?;
                settle(&session);
            }
            "video" => {
                // The media address comes from the page itself, never from the model's guess.
                // A lecture link the agent chose (such as a Kaltura media address) is used directly; otherwise the page is searched.
                let chosen = a["url"].as_str().unwrap_or("").to_string();
                let found = if chosen.starts_with("https://") { json!([chosen]) } else { session.script(MEDIA_JS)? };
                let media: Vec<String> = found.as_array().cloned().unwrap_or_default().iter()
                    .filter_map(|v| v.as_str().map(String::from))
                    .filter(|u| on_university(u) || is_media_host(u))
                    .collect();
                feedback = match media.first() {
                    None => {
                        let fails = state.video_fails.entry(course.clone()).or_insert(0);
                        *fails += 1;
                        let tries = *fails;
                        if tries >= VIDEO_TRIES {
                            plan::mark_visited(&course, driver_href.as_deref().unwrap_or(&url))?;
                            // Closing the stage ends the videos loop for this run. Without it the gallery fallback offers the
                            // same page again straight away, and the agent cycles between the outline and the gallery.
                            plan::fail(&course, "videos", &format!("no lecture stream found after {VIDEO_TRIES} tries"))?;
                            state.video_fails.insert(course.clone(), 0);
                            format!("No stream was found for this lecture after {VIDEO_TRIES} tries; the videos stage is closed for this run.")
                        } else {
                            format!("No video stream is on this page (try {tries} of {VIDEO_TRIES}). Open the lecture's More options menu and choose Download on the video file; the system transcribes downloaded videos.")
                        }
                    }
                    Some(u) if lectures::covered(u).is_some() => format!(
                        "Already covered ({}): it is not played again. Choose a lecture that is not covered yet. Covered: {}",
                        lectures::covered(u).unwrap_or_default(),
                        lectures::ids().join(", ")
                    ),
                    Some(u) => {
                    // The transcript is made in the background while the lecture plays in the portal, so you can hear it.
                    let mut transcript = None;
                    let (played, watched) = play_in_portal(&session, u, &mut |lecture: &str| {
                        let (c, link) = (course.clone(), lecture.to_string());
                        transcript = Some(std::thread::spawn(move || video(&c, &link)));
                    });
                    let result = match transcript.map(|t| t.join().unwrap_or_else(|_| Err("the transcription thread crashed".to_string()))).unwrap_or_else(|| Err("no lecture was found to play".to_string())) {
                    Ok(made) if !made.is_empty() => {
                        let names: Vec<String> = made.split(", ").map(String::from).collect();
                        crate::notify::send(&format!("🎓 Lecture covered · {course} · {}", made.replace(".wav", "")));
                        auto_read(&mut state, &mut seen_files, &course, &names)
                    }
                    Ok(_) => "No new audio was produced from that address. Try the video's own page address from the controls.".into(),
                    Err(e) => {
                        let fails = state.video_fails.entry(course.clone()).or_insert(0);
                        *fails += 1;
                        if *fails >= VIDEO_TRIES {
                            plan::fail(&course, "videos", &format!("video download failed {fails} times: {e}"))?;
                        }
                        format!("Video step failed: {e} (try {fails} of {VIDEO_TRIES}). Try the lecture's own page again.")
                    }
                    };
                    // Only a real lecture (its Kaltura id) is recorded as covered. A page address stored here made the outline
                    // look "already covered" and the same step repeated.
                    if let Some(w) = watched.as_deref() {
                        lectures::mark(w, &course, a["title"].as_str().unwrap_or(""), "played")?;
                    }
                    crate::db::outcome("video", "gallery", "play+transcribe", played.starts_with("Played") || !result.starts_with("Video step failed"), &played);
                    format!("{played} {result}")
                    }
                };
                log(&feedback)?;
            }
            "ask_user" => {
                let question = a["question"].as_str().unwrap_or("").to_string();
                log(&format!("asked you: {question}"))?;
                state.waiting = question;
                state.save()?;
                return Ok(());
            }
            "done" => {
                // The run only ends when every course the goal names has notes. Otherwise it keeps going.
                let (complete_now, pending) = plan::complete(goal, &state.reads);
                let idle = plan::next_material_item(goal, &state.reads, &state.acquire_tries).is_none()
                    && plan::next_unticked(goal, &state.reads, &state.marked, &state.mark_tries).is_none()
                    && plan::next_read_file(goal, &state.reads).is_none()
                    && plan::next_driver_item(goal, &state.reads).is_none();
                if !complete_now && !idle {
                    feedback = format!("Not finished yet. Still to do: {}", pending.join("; "));
                    log(&feedback)?;
                    continue;
                }
                log("done")?;
                ff::keep_open(false);
                return Ok(());
            }
            "" => {
                feedback = "Your reply had no action. Reply with exactly one action in the JSON.".into();
                log(&feedback)?;
            }
            other => return Err(format!("Jev returned an unknown action: {other}")),
        }
        state.history = history.clone();
        state.clicks = clicks.clone();
        state.save()?;
        // One line per step, so the log shows what happened without reading the trace: what was done and what came back.
        let outcome: String = if feedback.trim().is_empty() { "ok".into() } else { one_line_log(&feedback) };
        log(&format!("result step {step} | {action} | {outcome}"))?;
        ledger::record(json!({
            "step": step, "course": course, "stage": plan::next_stage(&course, &state.reads),
            "action": action, "index": a["index"], "url_before": url, "target": a["url"], "file": a["file"],
            "driver": driver_active, "thought": trace::cut(thought),
            "result": trace::cut(&feedback)
        }));
        crate::db::snapshot(&goal_courses(goal), &state.reads);
    }
    log("stopped: step limit reached")?;
    Ok(())
}

/// Gives Jev the first part of each new file (or transcript) in the same step, so it does not need an extra call just
/// to start reading. Counts that part against the file's read limit. Returns the feedback text.
fn auto_read(state: &mut State, seen_files: &mut String, course: &str, names: &[String]) -> String {
    let mut out = format!("Saved to the course folder: {}.\n", names.join(", "));
    if let Some(first) = names.first() {
        let key = format!("{course}/{first}");
        if let Ok(t) = fs::read_to_string(text_path(course, first)) {
            let total = t.chars().count();
            let chunk: String = t.chars().take(CHUNK).collect();
            seen_files.push_str(&chunk);
            *state.reads.entry(key).or_insert(0) += 1;
            out.push_str(&format!("First part of {first} (total {total} characters):\n{chunk}\n"));
            out.push_str(if CHUNK < total {
                "Continue with read_file and offset 16000 if you need more."
            } else {
                "That is the whole file."
            });
        }
    }
    out
}

/// Runs inside one frame: starts the lecture video whose player belongs to the lecture id in arguments[0] (any video when
/// it is empty). Returns [duration, paused, ended, currentTime], or null when the frame has no such video.
const PLAY_JS: &str = r#"const id = arguments[0];
if (id && !location.href.includes(id)) return null;
const b = document.querySelector('.playkit-pre-playback-play-button'); if (b) b.click();
const v = document.querySelector('video'); if (!v) return null;
v.muted = false; if (v.paused && !v.ended) v.play().catch(() => {});
return [v.duration || 0, v.paused, v.ended, v.currentTime];"#;

/// Moves into a frame by its path of positions from the top page (the empty path is the page itself).
pub(crate) fn enter_frame(session: &Session, path: &[u32]) {
    let _ = session.switch_frame(None);
    for i in path {
        let _ = session.switch_frame(Some(*i));
    }
}

/// The first frame (searching `depth` frames deep) where `js` gives a real answer: its path and the answer. The player
/// sits inside the portal's embeds, so each frame is tried in turn.
pub(crate) fn find_in_frames(session: &Session, js: &str, args: &[serde_json::Value], path: Vec<u32>, depth: u32) -> Option<(Vec<u32>, serde_json::Value)> {
    enter_frame(session, &path);
    if let Ok(v) = session.script_args(js, args.to_vec()) {
        if !v.is_null() && v != json!(false) {
            return Some((path, v));
        }
    }
    if depth == 0 {
        return None;
    }
    let n = session.script("return window.frames.length;").ok().and_then(|v| v.as_u64()).unwrap_or(0) as u32;
    (0..n).find_map(|i| {
        let mut p = path.clone();
        p.push(i);
        find_in_frames(session, js, args, p, depth - 1)
    })
}

/// The first link that matches the wanted lecture and is not one of the covered ones (arguments[1]). Clicks it and returns
/// its address.
const OPEN_MEDIA_JS: &str = r#"const a = Array.from(document.querySelectorAll('a[href*="/media/"]'))
  .find(x => x.href.includes(arguments[0]) && !arguments[1].some(id => x.href.includes(id)));
if (!a) return false; a.click(); return a.href;"#;

/// The entry id in a Kaltura media address ("…/media/t/1_abc/123" gives "1_abc"); empty for any other address.
fn media_id(url: &str) -> &str {
    url.split("/media/t/").nth(1).and_then(|r| r.split('/').next()).unwrap_or("")
}

/// Plays the lecture in the visible browser, so the student hears it, and waits until it ends. Returns a short report and
/// the address of the lecture that was really played (None when nothing was).
fn play_in_portal(session: &Session, url: &str, on_lecture: &mut dyn FnMut(&str)) -> (String, Option<String>) {
    let out = play(session, url, on_lecture);
    let _ = session.switch_frame(None);
    out
}

/// The player loads after the page does: look for the lecture's player for about 15 seconds.
fn look_for_video(session: &Session, id: &str) -> Option<Vec<u32>> {
    for _ in 0..5 {
        if let Some((path, _)) = find_in_frames(session, PLAY_JS, &[json!(id)], Vec::new(), 3) {
            return Some(path);
        }
        sleep(Duration::from_secs(3));
    }
    None
}

fn play(session: &Session, url: &str, on_lecture: &mut dyn FnMut(&str)) -> (String, Option<String>) {
    // A lecture's own media address is an empty shell outside a Blackboard launch, so it is never opened: the agent
    // reaches the lecture through the portal (courses, course, lecture page) and plays it where it is.
    if on_university(url) && session.goto(url).is_err() {
        return ("Could not open the lecture page to play it.".into(), None);
    }
    settle(session);
    // Click the wanted lecture first: the gallery frame may already hold some other player, and playing that one would
    // repeat the same video. A gallery address names no lecture, so it gets the first one not covered yet.
    let mut id = media_id(url).to_string();
    let mut lecture = if id.is_empty() { None } else { Some(url.to_string()) };
    let args = [json!(id), json!(lectures::ids())];
    let mut clicked = find_in_frames(session, OPEN_MEDIA_JS, &args, Vec::new(), 3);
    if clicked.is_none() && id.is_empty() {
        // A course page, not a gallery: open the course's lecture gallery first, then pick a lecture from it.
        enter_frame(session, &[]);
        // The course page fills in after it loads, and its content list is collapsed until its section is opened.
        crate::sync::wait_until(session, "return document.body.innerText.includes('Course content');", 40);
        let _ = session.script(crate::sync::EXPAND_JS);
        sleep(Duration::from_secs(3));
        if session.script_args(crate::sync::OPEN_ROW_JS, vec![json!("Kaltura|Lecture recordings")]).ok() == Some(json!(true)) {
            settle(session);
            sleep(Duration::from_secs(6));
            for _ in 0..5 {
                clicked = find_in_frames(session, OPEN_MEDIA_JS, &args, Vec::new(), 3);
                if clicked.is_some() {
                    break;
                }
                sleep(Duration::from_secs(3));
            }
        }
    }
    if let Some((_, href)) = clicked {
        let href = href.as_str().unwrap_or("").to_string();
        id = media_id(&href).to_string();
        lecture = Some(href);
        sleep(Duration::from_secs(3));
    }
    // The transcript starts as soon as the lecture is known, while it plays.
    if let Some(l) = &lecture {
        on_lecture(l);
    }
    let Some(path) = look_for_video(session, &id) else {
        let _ = session.switch_frame(None);
        let seen = session.script("return [location.href, document.title, ...Array.from(document.querySelectorAll('iframe')).map(f => f.src)].join(' | ');").ok();
        let page = seen.and_then(|v| v.as_str().map(String::from)).unwrap_or_default();
        return (format!("No player for lecture '{id}' was found, so nothing was played. Page: {page}"), None);
    };
    let (mut last, mut still) = (-1.0, 0);
    loop {
        sleep(Duration::from_secs(5));
        enter_frame(session, &path);
        let Ok(s) = session.script_args(PLAY_JS, vec![json!(id)]) else { return ("Playback stopped: the page went away.".into(), lecture) };
        let (dur, ended, now) = (s[0].as_f64().unwrap_or(0.0), s[2].as_bool().unwrap_or(false), s[3].as_f64().unwrap_or(0.0));
        if ended {
            return (format!("Played lecture {id} to the end ({:.0} min).", dur / 60.0), lecture);
        }
        still = if now > last { 0 } else { still + 1 };
        last = now;
        if (now as u64) % 60 < 5 {
            eprintln!("playing {id}: {now:.0} s of {dur:.0} s");
        }
        // ponytail: one minute without progress counts as stalled; a longer buffering pause ends playback early.
        if still >= 12 {
            return (format!("Playback of lecture {id} stalled at {now:.0} s of {dur:.0} s."), None);
        }
    }
}

/// Waits until the page has finished loading, then a short pause for scripts to settle. Faster than fixed sleeps.
pub(crate) fn settle(session: &Session) {
    // Up to 30 seconds: the course list can take a while to replace its loading placeholders.
    for _ in 0..120 {
        if session.script(READY_JS).ok().and_then(|v| v.as_bool()) == Some(true) {
            break;
        }
        sleep(Duration::from_millis(250));
    }
    sleep(Duration::from_millis(600));
}

/// Extracts the study files of a zip archive (documents, slides, text, media) into `into`, by their base names.
/// Returns the names written. Entries of other types and existing files are skipped.
fn unzip_into(archive: &Path, into: &Path) -> Result<Vec<String>, String> {
    let file = fs::File::open(archive).map_err(|e| format!("{}: {e}", archive.display()))?;
    let mut zip = zip::ZipArchive::new(file).map_err(|e| format!("{}: {e}", archive.display()))?;
    let mut written = Vec::new();
    for i in 0..zip.len() {
        let mut entry = zip.by_index(i).map_err(|e| e.to_string())?;
        if entry.is_dir() {
            continue;
        }
        let base = entry.name().rsplit('/').next().unwrap_or("").to_string();
        let lower = base.to_lowercase();
        let wanted = [".pdf", ".pptx", ".docx", ".txt", ".md", ".mp4", ".mkv", ".webm", ".mov", ".m4a", ".mp3"];
        if base.is_empty() || !wanted.iter().any(|e| lower.ends_with(e)) {
            continue;
        }
        let dest = into.join(&base);
        if dest.exists() {
            continue;
        }
        let mut out = fs::File::create(&dest).map_err(|e| format!("{base}: {e}"))?;
        std::io::copy(&mut entry, &mut out).map_err(|e| format!("{base}: {e}"))?;
        written.push(base);
    }
    Ok(written)
}

/// The name a download has without Firefox's copy counter: "Archive(1).zip" gives "Archive.zip".
fn without_copy_counter(name: &str) -> String {
    match (name.rfind('('), name.rfind(')')) {
        (Some(open), Some(close)) if close > open && name[open + 1..close].chars().all(|c| c.is_ascii_digit()) => {
            format!("{}{}", &name[..open], &name[close + 1..])
        }
        _ => name.to_string(),
    }
}

/// Moves every finished file in the downloads folder into the course folder, extracts text from PDFs and text files,
/// and indexes that text. Unpacks zip archives first. Returns the names moved.
fn collect_downloads(key: &str, downloads: &Path, course: &str) -> Result<Vec<String>, String> {
    let slug = slug(course);
    let files = PathBuf::from(COURSES).join(&slug).join("files");
    let texts = PathBuf::from(COURSES).join(&slug).join("text");
    let mut saved = Vec::new();
    if file_names(downloads).is_empty() {
        return Ok(saved);
    }
    fs::create_dir_all(&files).map_err(|e| e.to_string())?;
    fs::create_dir_all(&texts).map_err(|e| e.to_string())?;
    // Zip archives are unpacked here, so their study files go through the same steps as any other download.
    for name in file_names(downloads).into_iter().filter(|n| n.to_lowercase().ends_with(".zip") && !n.ends_with(".part")) {
        match unzip_into(&downloads.join(&name), downloads) {
            Ok(inside) => log(&format!("unpacked {name}: {} study file(s) inside", inside.len()))?,
            Err(e) => log(&format!("could not unpack {name}: {e}"))?,
        }
    }
    let names = file_names(downloads);
    for name in names {
        if name.ends_with(".part") {
            continue;
        }
        let dest = files.join(&name);
        // The same download twice (Firefox's "(1)" copy) adds nothing: the copy is dropped, not stored and read again.
        let copy_of_saved = files.read_dir().ok().into_iter().flatten().flatten().any(|e| {
            let same_size = e.metadata().map(|m| m.len()).ok() == fs::metadata(downloads.join(&name)).map(|m| m.len()).ok();
            same_size && without_copy_counter(&e.file_name().to_string_lossy()) == without_copy_counter(&name)
        });
        if copy_of_saved {
            fs::remove_file(downloads.join(&name)).ok();
            log(&format!("skipped duplicate download: {name}"))?;
            continue;
        }
        fs::rename(downloads.join(&name), &dest).map_err(|e| format!("{name}: {e}"))?;
        let text = texts.join(format!("{name}.txt"));
        let lower = name.to_lowercase();
        let extracted = if lower.ends_with(".pdf") {
            Command::new(crate::tools::path("pdftotext")).arg("-layout").arg(&dest).arg(&text).status().map(|s| s.success()).unwrap_or(false)
        } else if MEDIA_EXT.iter().any(|e| lower.ends_with(e)) {
            match transcribe_media(course, &dest, &name) {
                Ok(()) => true,
                Err(e) => {
                    log(&format!("could not transcribe {name}: {e}"))?;
                    false
                }
            }
        } else if lower.ends_with(".pptx") {
            match pptx_text(&dest) {
                Some(t) => fs::write(&text, t).is_ok(),
                None => false,
            }
        } else if lower.ends_with(".txt") || lower.ends_with(".md") {
            fs::copy(&dest, &text).is_ok()
        } else {
            false
        };
        if extracted {
            if let Err(e) = vector::index_file(key, &text) {
                log(&format!("indexing {} failed: {e}", text.display()))?;
            }
        } else {
            log(&format!("no text extracted from {name} (type not supported yet)"))?;
        }
        log(&format!("saved file: {}", dest.display()))?;
        saved.push(name);
    }
    Ok(saved)
}

/// Prints the markup around the first few content items of a page and every label that mentions progress. Read-only.
const PROBE_JS: &str = r#"const rows = [];
const leaves = Array.from(document.querySelectorAll('span, div, a, h3, h4')).filter(e => e.children.length === 0 && /Slides|Literature|Assignment|Using AI|Kaltura|Lecture/.test(e.textContent) && e.textContent.length < 90);
for (const e of leaves) {
  let row = e;
  for (let i = 0; i < 8 && row.parentElement; i++) {
    row = row.parentElement;
    if (row.tagName === 'LI' || row.querySelector('svg')) break;
  }
  rows.push({ text: e.textContent.trim(), html: row.outerHTML.replace(/class="[^"]*"/g, '').slice(0, 1400) });
  if (rows.length >= 4) break;
}
const labels = Array.from(document.querySelectorAll('[aria-label],[title]')).map(e => e.getAttribute('aria-label') || e.title).filter(t => /start|progress|complet|done|mark/i.test(t));
return { rows, labels };"#;

/// One-off look at the portal's progress marks on one page, then closes the browser.
pub fn probe(url: &str) -> Result<(), String> {
    let session = Session::start_with(false, None)?;
    session.goto(url)?;
    settle(&session);
    sleep(Duration::from_secs(8));
    // Open the collapsed sections that carry the progress bars (read-only: it only expands them).
    let opened = session.script("const bs = Array.from(document.querySelectorAll('[aria-expanded=\"false\"]')).filter(b => /Course content|released items|started/i.test((b.closest('section, li, div[class]') || b).innerText || '')).slice(0, 4); bs.forEach(b => b.click()); return bs.map(b => b.getAttribute('aria-label') || b.innerText.slice(0, 40));")?;
    println!("expanded: {opened}");
    sleep(Duration::from_secs(4));
    println!("{}", serde_json::to_string_pretty(&session.script(PROBE_JS)?).unwrap_or_default());
    ff::keep_open(false);
    drop(session);
    ff::close_automation();
    Ok(())
}

/// Test run of the portal playback on one lecture address, without the agent loop.
pub fn test_play(url: &str) -> Result<(), String> {
    let session = Session::start_with(false, None)?;
    println!("{}", play_in_portal(&session, url, &mut |_| {}).0);
    Ok(())
}

/// Test run of the video step on one lecture address, without the agent loop.
pub fn test_video(course: &str, url: &str) -> Result<(), String> {
    let made = video(course, url)?;
    println!("transcribed: {made}");
    Ok(())
}

/// Downloads a lecture's audio with yt-dlp (using your Firefox login), transcribes it locally with Whisper, and saves
/// the transcript where read_file can find it. Returns the audio file names that were transcribed.
fn video(course: &str, url: &str) -> Result<String, String> {
    let slug = slug(course);
    let audio = PathBuf::from(COURSES).join(&slug).join("audio");
    let texts = PathBuf::from(COURSES).join(&slug).join("text");
    fs::create_dir_all(&audio).map_err(|e| e.to_string())?;
    fs::create_dir_all(&texts).map_err(|e| e.to_string())?;
    let before = file_names(&audio);
    // Kaltura lectures download without a login, so no browser cookies are read (Chrome and Edge keep theirs encrypted on
    // Windows). STUDYBOT_YTDLP_COOKIES (for example "firefox") is tried only if the plain download fails.
    let ytdlp = crate::tools::path("yt-dlp");
    let run = |extra: &[&str]| {
        let mut c = Command::new(&ytdlp);
        c.args(["-x", "--audio-format", "wav", "--no-playlist"]).args(extra);
        if let Some(dir) = crate::tools::ffmpeg_dir() {
            c.args(["--ffmpeg-location", dir.as_str()]);
        }
        c.arg("-o").arg(audio.join("%(title)s.%(ext)s")).arg(url).status()
    };
    let mut downloaded = run(&[]).map_err(|e| format!("yt-dlp: {e}"))?;
    if !downloaded.success() {
        if let Ok(browser) = std::env::var("STUDYBOT_YTDLP_COOKIES") {
            downloaded = run(&["--cookies-from-browser", browser.as_str()]).map_err(|e| format!("yt-dlp: {e}"))?;
        }
    }
    if !downloaded.success() {
        return Err("yt-dlp could not download the audio from that address".into());
    }
    let whisper = crate::tools::path("whisper");
    let mut made = Vec::new();
    for name in file_names(&audio) {
        if before.contains(&name) {
            continue;
        }
        let stem = Path::new(&name).file_stem().unwrap_or_default().to_string_lossy().into_owned();
        let ok = Command::new(&whisper)
            .arg(audio.join(&name))
            .args(["--model", "small", "--output_format", "txt", "--output_dir"])
            .arg(&texts)
            .status()
            .map(|s| s.success())
            .unwrap_or(false);
        if !ok {
            return Err(format!("whisper could not transcribe {name}"));
        }
        // Whisper names its output after the audio stem; keep the audio's full name so read_file can find it.
        fs::rename(texts.join(format!("{stem}.txt")), texts.join(format!("{name}.txt"))).map_err(|e| e.to_string())?;
        log(&format!("transcribed: {}", texts.join(format!("{name}.txt")).display()))?;
        made.push(name);
    }
    Ok(made.join(", "))
}

/// True for a lecture hosting service (video players used by the university).
fn is_media_host(url: &str) -> bool {
    let u = url.to_lowercase();
    ["kaltura", "panopto", "stream.microsoft", "sharepoint", "youtube", "vimeo", "mediasite", "echo360"].iter().any(|h| u.contains(h))
}

/// True for an https address on the university site that is not a login or single sign-on page.
fn on_university(url: &str) -> bool {
    let Some(rest) = url.strip_prefix("https://") else { return false };
    let host = rest.split('/').next().unwrap_or("");
    let lower = url.to_lowercase();
    host.ends_with("uhasselt.be") && !lower.contains("login") && !lower.contains("saml") && !lower.contains("sso")
}

/// Course names the goal asks for, read from "Cover these open courses: A, B, C." Empty when the goal names none.
fn goal_courses(goal: &str) -> Vec<String> {
    let Some(start) = goal.find("courses:") else { return Vec::new() };
    let rest = &goal[start + "courses:".len()..];
    let list = rest.split(". ").next().unwrap_or("");
    list.split(',').map(|c| c.trim().trim_end_matches('.').to_string()).filter(|c| !c.is_empty()).collect()
}

/// Text of a PowerPoint file: every slide's text, in slide order. Read from the file's own XML, no conversion tool.
fn pptx_text(path: &Path) -> Option<String> {
    use std::io::Read;
    let mut zip = zip::ZipArchive::new(fs::File::open(path).ok()?).ok()?;
    let mut slides: Vec<(u32, String)> = zip
        .file_names()
        .filter_map(|n| Some((n.strip_prefix("ppt/slides/slide")?.strip_suffix(".xml")?.parse().ok()?, n.to_string())))
        .collect();
    slides.sort();
    let mut out = String::new();
    for (num, name) in slides {
        let mut xml = String::new();
        zip.by_name(&name).ok()?.read_to_string(&mut xml).ok()?;
        out.push_str(&format!("--- slide {num}\n{}\n", slide_text(&xml)));
    }
    Some(out)
}

/// The text runs (<a:t>...</a:t>) of one slide, joined by spaces, with the XML escapes undone.
fn slide_text(xml: &str) -> String {
    let (mut parts, mut rest) = (Vec::new(), xml);
    while let Some(i) = rest.find("<a:t>") {
        rest = &rest[i + 5..];
        let Some(j) = rest.find("</a:t>") else { break };
        parts.push(rest[..j].replace("&lt;", "<").replace("&gt;", ">").replace("&quot;", "\"").replace("&apos;", "'").replace("&amp;", "&"));
        rest = &rest[j + 6..];
    }
    parts.join(" ")
}

pub(crate) fn save_note(course: &str, title: &str, source_url: &str, quote: &str, markdown: &str) -> Result<String, String> {
    let dir = PathBuf::from(COURSES).join(slug(course)).join("notes");
    fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let path = dir.join(format!("{}.md", slug(title)));
    let body = format!("# {title}\n\nSource: {source_url}\n\n> {quote}\n\n{markdown}\n");
    fs::write(&path, body).map_err(|e| format!("{}: {e}", path.display()))?;
    log(&format!("saved note: {}", path.display()))?;
    Ok(path.display().to_string())
}

/// The goal course a page belongs to, judged from its title first and then its text. None when no course is named there.
fn course_on_page(goal: &str, title: &str, text: &str) -> Option<String> {
    let title = title.to_lowercase();
    let text = text.to_lowercase();
    let courses = goal_courses(goal);
    courses
        .iter()
        .find(|c| title.contains(&c.to_lowercase()))
        .or_else(|| courses.iter().find(|c| text.contains(&c.to_lowercase())))
        .cloned()
}

/// The saved folder of a course, found by its name.
fn course_dir(name: &str) -> Option<PathBuf> {
    let key = slug(name);
    fs::read_dir(COURSES)
        .ok()?
        .flatten()
        .map(|d| d.path())
        .find(|p| p.file_name().map(|n| n.to_string_lossy().contains(&key)).unwrap_or(false))
}

/// Everything saved as text for a course, read from disk. A quote must appear here or on the current page.
fn course_text(course: &str) -> String {
    let Some(dir) = course_dir(course) else { return String::new() };
    let mut names: Vec<String> = file_names(&dir.join("text")).into_iter().collect();
    names.sort();
    let mut out = String::new();
    for n in names {
        if let Ok(t) = fs::read_to_string(dir.join("text").join(&n)) {
            out.push_str(&t);
            out.push('\n');
        }
    }
    out
}

/// The course whose saved text holds this file: the named course if it has the file, otherwise the course that does.
fn text_course(file: &str, named: &str) -> String {
    let base = file.strip_suffix(".txt").unwrap_or(file);
    let has = |dir: &Path| dir.join("text").join(format!("{base}.txt")).exists();
    if let Some(dir) = course_dir(named) {
        if has(&dir) {
            return dir.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_else(|| named.to_string());
        }
    }
    if let Ok(courses) = fs::read_dir(COURSES) {
        for c in courses.flatten() {
            if has(&c.path()) {
                return c.file_name().to_string_lossy().into_owned();
            }
        }
    }
    named.to_string()
}

/// Sentences of a text: split at line ends and full stops. Short fragments are dropped.
pub(crate) fn split_sentences(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    for line in text.lines() {
        for part in line.split(". ") {
            let t = part.trim().trim_end_matches('.').trim();
            if t.chars().count() >= 25 {
                out.push(t.to_string());
            }
        }
    }
    out
}

/// True when the quote appears in text the agent has actually read (whitespace and case ignored).
pub(crate) fn grounded(quote: &str, page: &str, files: &str) -> bool {
    let norm = |s: &str| s.split_whitespace().collect::<Vec<_>>().join(" ").to_lowercase();
    let q = norm(quote);
    norm(page).contains(&q) || norm(files).contains(&q)
}

pub(crate) fn text_path(course: &str, file: &str) -> PathBuf {
    let dir = course_dir(course).unwrap_or_else(|| PathBuf::from(COURSES).join(slug(course)));
    let base = file.strip_suffix(".txt").unwrap_or(file);
    let direct = dir.join("text").join(format!("{base}.txt"));
    if direct.exists() {
        return direct;
    }
    // The file may belong to another course than the one named: search every course's text folder for it.
    if let Ok(courses) = fs::read_dir(COURSES) {
        for c in courses.flatten() {
            let candidate = c.path().join("text").join(format!("{base}.txt"));
            if candidate.exists() {
                return candidate;
            }
        }
    }
    direct
}

fn file_names(dir: &Path) -> HashSet<String> {
    fs::read_dir(dir)
        .map(|rd| rd.flatten().filter(|e| e.path().is_file()).map(|e| e.file_name().to_string_lossy().into_owned()).collect())
        .unwrap_or_default()
}

fn absolute(rel: &str) -> Result<PathBuf, String> {
    Ok(std::env::current_dir().map_err(|e| e.to_string())?.join(rel))
}

fn slug(s: &str) -> String {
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

/// knowledge/progress.md: for each course in the goal, what is saved and what is still to do. Rebuilt from the course
/// folders, so it always matches what is really on disk.
fn write_progress(goal: &str) {
    let mut out = String::from("# Progress\n\nRebuilt by the agent from the course folders.\n\n");
    let courses = goal_courses(goal);
    if courses.is_empty() {
        out.push_str("The goal names no courses.\n");
    }
    for name in courses {
        let key = slug(&name);
        let dir = fs::read_dir(COURSES).ok().and_then(|rd| {
            rd.flatten()
                .map(|d| d.path())
                .find(|p| p.file_name().map(|n| n.to_string_lossy().contains(&key)).unwrap_or(false))
        });
        let (files, texts, audio, notes) = match &dir {
            Some(d) => (
                file_names(&d.join("files")).len(),
                file_names(&d.join("text")).len(),
                file_names(&d.join("audio")).len(),
                file_names(&d.join("notes")).len(),
            ),
            None => (0, 0, 0, 0),
        };
        let status = if notes > 0 {
            "notes started"
        } else if files + audio > 0 {
            "material collected"
        } else {
            "not started"
        };
        out.push_str(&format!(
            "## {name}\n- Status: {status}\n- Files saved: {files}\n- Texts ready to read: {texts}\n- Lecture audio: {audio}\n- Notes: {notes}\n\n"
        ));
    }
    let _ = fs::write("knowledge/progress.md", out);
}

/// Log lines sent to the student as they are: a question for them, a stop that needs them, or a finished run. Finished
/// notes and lectures are sent as readable messages from where they happen, not from the log.
const MILESTONES: [&str; 3] = ["asked you:", "stopped", "done"];

/// The first 160 characters of a message on one line, for the log.
fn one_line_log(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ").chars().take(160).collect()
}

fn log(line: &str) -> Result<(), String> {
    println!("{line}");
    if MILESTONES.iter().any(|m| line.starts_with(m)) {
        crate::notify::send(line);
    }
    let mut f = fs::OpenOptions::new().create(true).append(true).open(LOG).map_err(|e| format!("{LOG}: {e}"))?;
    writeln!(f, "- {line}").map_err(|e| e.to_string())
}

/// Adds a file you downloaded yourself to a course: copies it into the course's files, then makes its text (documents) or
/// its transcript (lecture video or audio). The agent reads it like any file it downloaded.
pub fn ingest(course: &str, src: &Path) -> Result<(), String> {
    let name = src.file_name().ok_or("bad file name")?.to_string_lossy().into_owned();
    let folder = plan::course_folder(course);
    let files = folder.join("files");
    let texts = folder.join("text");
    fs::create_dir_all(&files).map_err(|e| e.to_string())?;
    fs::create_dir_all(&texts).map_err(|e| e.to_string())?;
    let dest = files.join(&name);
    fs::copy(src, &dest).map_err(|e| format!("{}: {e}", src.display()))?;
    let lower = name.to_lowercase();
    if MEDIA_EXT.iter().any(|e| lower.ends_with(e)) {
        transcribe_media(course, &dest, &name)?;
        println!("transcript saved for {name}");
    } else if lower.ends_with(".pdf") {
        let ok = Command::new(crate::tools::path("pdftotext")).arg("-layout").arg(&dest).arg(texts.join(format!("{name}.txt"))).status().map(|s| s.success()).unwrap_or(false);
        if !ok {
            return Err("pdftotext could not read this PDF".into());
        }
        println!("text saved for {name}");
    } else if lower.ends_with(".pptx") {
        let text = pptx_text(&dest).ok_or("could not read the slides")?;
        fs::write(texts.join(format!("{name}.txt")), text).map_err(|e| e.to_string())?;
        println!("slide text saved for {name}");
    } else if lower.ends_with(".txt") || lower.ends_with(".md") {
        fs::copy(&dest, texts.join(format!("{name}.txt"))).map_err(|e| e.to_string())?;
        println!("text saved for {name}");
    } else {
        println!("copied {name}; this file type has no text extraction yet");
    }
    Ok(())
}

#[cfg(test)]
mod download_tests {
    use super::*;
    use std::io::Write;

    fn scratch(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("studybot-test-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    /// A zip archive with study files and one file the agent does not read is unpacked: the study files come out, the rest does not.
    #[test]
    fn zip_unpacks_study_files_only() {
        let dir = scratch("zip");
        let zip_path = dir.join("Archive.zip");
        {
            let mut w = zip::ZipWriter::new(fs::File::create(&zip_path).unwrap());
            let opts = zip::write::SimpleFileOptions::default();
            w.start_file("slides/Lecture 1.pdf", opts).unwrap();
            w.write_all(b"pdf bytes").unwrap();
            w.start_file("slides/notes.txt", opts).unwrap();
            w.write_all(b"plain text of the lecture").unwrap();
            w.start_file("slides/image.png", opts).unwrap();
            w.write_all(b"png bytes").unwrap();
            w.finish().unwrap();
        }
        let out = dir.join("out");
        fs::create_dir_all(&out).unwrap();
        let mut got = unzip_into(&zip_path, &out).unwrap();
        got.sort();
        assert_eq!(got, vec!["Lecture 1.pdf".to_string(), "notes.txt".to_string()]);
        assert!(!out.join("image.png").exists());
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn firefox_copy_counter_is_stripped() {
        assert_eq!(without_copy_counter("Archive(1).zip"), "Archive.zip");
        assert_eq!(without_copy_counter("Archive.zip"), "Archive.zip");
        assert_eq!(without_copy_counter("Chapter (final).pdf"), "Chapter (final).pdf", "only pure numbers are a copy counter");
    }
}

#[cfg(test)]
mod portal_guard_tests {
    use super::*;

    #[test]
    fn only_the_portal_host_is_allowed() {
        assert!(portal_address("https://bb.uhasselt.be/ultra/course"));
        assert!(portal_address("https://bb.uhasselt.be/ultra/courses/_21007_1/outline?x=1"));
        assert!(!portal_address("https://www.uhasselt.be/en/info-for/current-students/lessons-and-exams/study-guide"), "the public university site is outside the portal");
        assert!(!portal_address("https://bb.uhasselt.be.evil.example/x"), "a look-alike host is not the portal");
        assert!(!portal_address("http://bb.uhasselt.be/ultra/course"), "plain http is refused");
    }

    #[test]
    fn a_control_leading_off_the_portal_is_refused() {
        let page = json!({ "text": "Course content Study guide Handbook", "controls": [
            { "i": 0, "text": "Study guide", "href": "https://www.uhasselt.be/en/info-for/current-students/lessons-and-exams/study-guide" },
            { "i": 1, "text": "Handbook", "href": "https://bb.uhasselt.be/ultra/courses/_21005_1/document/_686117_1" } ] });
        let known = vec![];
        let off = json!({ "action": "click", "index": 0, "target_text": "Study guide", "observation": "Course content Study guide" });
        assert!(validate_action(&off, &page, &known).unwrap_err().contains("outside the Blackboard portal"));
        let on = json!({ "action": "click", "index": 1, "target_text": "Handbook", "observation": "Course content Handbook" });
        assert!(validate_action(&on, &page, &known).is_ok());
        let goto_off = json!({ "action": "goto", "url": "https://www.uhasselt.be/en/info-for/current-students/lessons-and-exams/study-guide", "observation": "Course content Study guide" });
        assert!(validate_action(&goto_off, &page, &[]).unwrap_err().contains("outside the Blackboard portal"));
    }
}
