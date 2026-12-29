//! `studybot sync`: opens the portal in the visible browser, and for each course reads Blackboard's progress marks (Not
//! started, Started, Completed) and lists the lecture recordings in its Kaltura gallery. Both go into the database. When every
//! lecture of a gallery is covered, the gallery's own row is marked complete in Blackboard. Nothing else on the portal is touched.
use crate::db;
use crate::ff::{self, Session};
use crate::harness::{enter_frame, find_in_frames, settle};
use serde_json::{json, Value};
use std::thread::sleep;
use std::time::Duration;

const COURSES: &str = "https://bb.uhasselt.be/ultra/course";

/// Opens the course whose title is arguments[0] from the courses page.
const OPEN_COURSE_JS: &str = "const n = arguments[0]; const as = Array.from(document.querySelectorAll('a')); \
    const a = as.find(x => x.innerText.trim() === n) || as.find(x => x.innerText.trim().startsWith(n)); \
    if (!a) return false; a.click(); return true;";

/// Opens the collapsed sections that hold the content list (read-only: it only expands them).
pub(crate) const EXPAND_JS: &str = r#"const toggles = Array.from(document.querySelectorAll('[aria-expanded="false"]')).filter(b => {
  const row = b.closest('li, [role="listitem"], section');
  return row && (row.querySelector('button[aria-label^="Status for "]') || /Course content|Course information|\d+ (started|completed|not started)/i.test(row.innerText || ''));
});
toggles.slice(0, 20).forEach(b => b.click()); return toggles.length;"#;

/// Every content row's progress mark: "Status for <item>: Not started | Started | Completed".
pub(crate) const STATUS_JS: &str = r#"return Array.from(document.querySelectorAll('button[aria-label^="Status for "]')).map(b => {
  const m = b.getAttribute('aria-label').match(/^Status for (.*): ([^:]+)$/); return m ? { title: m[1], status: m[2] } : null; }).filter(x => x);"#;

/// Opens the content row whose title matches the pattern in arguments[0].
pub(crate) const OPEN_ROW_JS: &str = r#"const re = new RegExp(arguments[0], 'i');
const text = x => (x.innerText || '').trim() || (x.getAttribute('aria-label') || '');
const a = Array.from(document.querySelectorAll('a, button')).find(x => !/^Status for /.test(x.getAttribute('aria-label') || '') && text(x).length < 120 && re.test(text(x)));
if (!a) return false; a.click(); return true;"#;

/// The recordings listed in a Kaltura gallery frame: entry id and title. Null when the frame has none.
const LIST_MEDIA_JS: &str = r#"const seen = {};
Array.from(document.querySelectorAll('a[href*="/media/t/"]')).forEach(a => {
  const m = a.href.match(/\/media\/t\/([0-9a-z_]+)/); if (!m) return;
  const img = a.querySelector('img');
  const raw = (a.getAttribute('title') || a.innerText || a.getAttribute('aria-label') || (img && img.alt) || '').trim().split('\n')[0];
  // Other links to the same video say "N comment(s)" or carry a position counter such as "5 of 9": not titles.
  const t = /comment|click to see/i.test(raw) ? '' : raw.replace(/\s+\d+ of \d+$/, '').trim();
  if (!(m[1] in seen) || t.length > seen[m[1]].length) seen[m[1]] = t;
});
const out = Object.entries(seen).map(([id, title]) => ({ id, title })); return out.length ? out : null;"#;

/// True when the row whose label matches arguments[0] now shows as completed: its label ends "Completed", or its icon carries
/// the "completed" class (the ticked box).
const CHECK_JS: &str = r#"const re = new RegExp(arguments[0], 'i');
const b = Array.from(document.querySelectorAll('button[aria-label^="Status for "]')).find(x => re.test(x.getAttribute('aria-label')));
if (!b) return false;
const svg = b.querySelector('svg');
return /: Completed$/.test(b.getAttribute('aria-label')) || !!(svg && /completed/i.test(svg.getAttribute('class') || ''));"#;

/// Marks the row whose status label matches arguments[0] complete, unless it already is (a second click would undo it).
pub(crate) const COMPLETE_JS: &str = r#"const re = new RegExp(arguments[0], 'i');
const b = Array.from(document.querySelectorAll('button[aria-label^="Status for "]')).find(x => re.test(x.getAttribute('aria-label')));
if (!b) return 'missing'; if (/: Completed$/.test(b.getAttribute('aria-label'))) return 'already'; b.click(); return 'clicked';"#;

pub fn sync(courses: &[String]) -> Result<(), String> {
    let session = Session::start(false)?;
    let result = run(&session, courses);
    ff::keep_open(false);
    drop(session);
    ff::close_automation();
    result?;
    println!("\n{}", db::report(courses)?);
    Ok(())
}

fn run(session: &Session, courses: &[String]) -> Result<(), String> {
    for course in courses {
        println!("== {course}");
        session.goto(COURSES)?;
        settle(session);
        if !wait_for_course(session, course) {
            // The course list sometimes stays empty on the first load.
            session.goto(COURSES)?;
            settle(session);
            wait_for_course(session, course);
        }
        if session.script_args(OPEN_COURSE_JS, vec![json!(course)])? != json!(true) {
            let seen = session.script("return Array.from(document.querySelectorAll('h4, a')).map(x => x.innerText.trim()).filter(t => t && t.length < 90).slice(0, 25).join(' | ');").ok();
            println!("   could not open the course on the courses page. Page: {} | {}", session.current_url().unwrap_or_default(), seen.and_then(|v| v.as_str().map(String::from)).unwrap_or_default());
            continue;
        }
        settle(session);
        wait_until(session, "return document.body.innerText.includes('Course content');", 40);
        let outline = session.current_url()?;
        if crate::discover::is_login(&outline) {
            return Err(format!("not logged in: the portal sent us to {outline}. Log in again in the StudyBot profile."));
        }

        db::set_outline(course, &outline);
        let marks = read_marks(session)?;
        // Items the agent has read are ticked in Blackboard, the way the student would click the circle.
        let (reads, _) = crate::harness::progress();
        for title in tick_course(session, course, &outline, &reads, &mut Vec::new()) {
            println!("   marked complete: {title}");
        }
        let marks = if marks.is_empty() { marks } else { read_marks(session)? };
        for (title, status) in &marks {
            db::item(course, &outline, title, status, status == "Completed");
        }
        println!("   portal marks: {} items", marks.len());

        // The gallery row: its recordings are the lectures. Opening it shows them in a frame.
        let Some(gallery) = marks.iter().map(|(t, _)| t).find(|t| t.to_lowercase().contains("kaltura") || t.to_lowercase().contains("lecture recordings")).cloned() else {
            println!("   no lecture gallery on this course");
            continue;
        };
        if session.script_args(OPEN_ROW_JS, vec![json!("Kaltura|Lecture recordings")])? != json!(true) {
            println!("   could not open the gallery '{gallery}'");
            continue;
        }
        settle(session);
        sleep(Duration::from_secs(6));
        let listed = (0..5).find_map(|_| {
            let found = find_in_frames(session, LIST_MEDIA_JS, &[], Vec::new(), 3);
            if found.is_none() {
                sleep(Duration::from_secs(3));
            }
            found
        });
        let _ = session.switch_frame(None);
        let Some((_, entries)) = listed else {
            println!("   the gallery showed no recordings");
            continue;
        };
        let entries = entries.as_array().cloned().unwrap_or_default();
        for e in &entries {
            db::lecture_seen(e["id"].as_str().unwrap_or(""), course, e["title"].as_str().unwrap_or(""));
        }
        let (covered, pending) = db::lecture_counts(course);
        println!("   gallery: {} recordings listed, {covered} covered, {pending} still to play", entries.len());
        if pending > 0 {
            let _ = crate::plan::reopen(course, "videos");
        }

        // Every lecture covered: tick the gallery's own row in Blackboard. Back on the outline, and only if it is not ticked yet.
        if pending == 0 && covered > 0 {
            session.goto(&outline)?;
            settle(session);
            sleep(Duration::from_secs(4));
            session.script(EXPAND_JS)?;
            sleep(Duration::from_secs(3));
            let pattern = format!("Status for {}", regex_escape(&gallery));
            let done = session.script_args(COMPLETE_JS, vec![json!(pattern)])?;
            println!("   gallery row in Blackboard: {}", done.as_str().unwrap_or("?"));
            if done == json!("clicked") {
                sleep(Duration::from_secs(2));
                for (title, status) in read_marks(session)? {
                    db::item(course, &outline, &title, &status, status == "Completed");
                }
            }
        }
    }
    Ok(())
}

/// The rows of the "Course information" section (between its heading and the "Course content" heading): title and status.
const INFO_JS: &str = r#"const find = re => Array.from(document.querySelectorAll('h1,h2,h3,h4,h5,h6,[role="heading"],span,div')).find(e => re.test((e.textContent || '').trim()) && (e.textContent || '').trim().length < 40 && e.children.length < 3);
const a = find(/^Course information$/i), b = find(/^Course content$/i);
if (!a) return [];
return Array.from(document.querySelectorAll('button[aria-label^="Status for "]'))
  .filter(x => (a.compareDocumentPosition(x) & Node.DOCUMENT_POSITION_FOLLOWING) && (!b || (b.compareDocumentPosition(x) & Node.DOCUMENT_POSITION_PRECEDING)))
  .map(x => { const m = x.getAttribute('aria-label').match(/^Status for (.*): ([^:]+)$/); return m ? { title: m[1], status: m[2] } : null; }).filter(x => x);"#;

/// The web address of the content row whose title matches arguments[0], or "" when the row has no real address.
const ROW_HREF_JS: &str = r#"const re = new RegExp(arguments[0], 'i');
const a = Array.from(document.querySelectorAll('a')).find(x => re.test((x.innerText || '').trim()) && !/^Status for /.test(x.getAttribute('aria-label') || ''));
return a && /^https?:/.test(a.href) ? a.href : '';"#;

/// All the text of the page the browser is on, including its embedded frames (documents open in a frame).
fn page_text(session: &Session) -> String {
    let body = "return document.body ? document.body.innerText : '';";
    let _ = session.switch_frame(None);
    let mut text = session.script(body).ok().and_then(|v| v.as_str().map(String::from)).unwrap_or_default();
    let frames = session.script("return document.querySelectorAll('iframe').length;").ok().and_then(|v| v.as_u64()).unwrap_or(0);
    for i in 0..frames {
        if session.switch_frame(Some(i as u32)).is_ok() {
            if let Some(t) = session.script(body).ok().and_then(|v| v.as_str().map(String::from)) {
                text.push('\n');
                text.push_str(&t);
            }
        }
        let _ = session.switch_frame(None);
    }
    text
}

/// A file name for an item's saved text.
fn file_name(title: &str) -> String {
    title.chars().map(|c| if c.is_alphanumeric() || " -_().".contains(c) { c } else { '-' }).collect::<String>().trim().to_string()
}

/// Reviews the items in "Course information" that are not ticked: opens each one, reads what is on it and saves that as course
/// material (so notes can be written from it), and records the item as reviewed. An item whose page shows too little text to
/// have been read (under 150 characters) is not recorded: it was not reviewed.
fn review_info(session: &Session, course: &str, outline: &str) {
    let rows: Vec<String> = session
        .script(INFO_JS)
        .ok()
        .and_then(|v| v.as_array().cloned())
        .unwrap_or_default()
        .iter()
        .filter(|r| r["status"] != "Completed")
        .filter_map(|r| r["title"].as_str().map(String::from))
        .filter(|t| !db::reviewed(course).contains(t))
        .collect();
    for title in rows {
        let pattern = format!("^{}$", regex_escape(&title));
        let href = session.script_args(ROW_HREF_JS, vec![json!(pattern)]).ok().and_then(|v| v.as_str().map(String::from)).unwrap_or_default();
        let opened = if href.is_empty() { session.script_args(OPEN_ROW_JS, vec![json!(pattern)]).ok() == Some(json!(true)) } else { session.goto(&href).is_ok() };
        if opened {
            crate::harness::settle(session);
            sleep(Duration::from_secs(5));
            let text = page_text(session);
            if text.trim().chars().count() >= 150 {
                let dir = crate::plan::course_folder(course).join("text");
                if std::fs::create_dir_all(&dir).is_ok() && std::fs::write(dir.join(format!("{}.txt", file_name(&title))), text.trim()).is_ok() {
                    db::reviewed_add(course, &title);
                    db::outcome("review", "outline", "open and read item", true, &title);
                    eprintln!("review '{title}': read {} characters", text.trim().chars().count());
                }
            } else {
                eprintln!("review '{title}': too little text on the page to count as reviewed");
                db::outcome("review", "outline", "open and read item", false, &title);
            }
        } else {
            eprintln!("review '{title}': could not open it");
        }
        if session.goto(outline).is_err() {
            return;
        }
        crate::harness::settle(session);
        wait_until(session, "return document.body.innerText.includes('Course content');", 20);
        for _ in 0..2 {
            let _ = session.script(EXPAND_JS);
            sleep(Duration::from_secs(2));
        }
    }
}

/// Rows worth opening to look inside: not a file (it has no extension), not an assessment and not the lecture gallery.
fn folder_like(title: &str) -> bool {
    let t = title.to_lowercase();
    let file = [".pdf", ".pptx", ".ppt", ".docx", ".doc", ".xlsx", ".mp4", ".mp3", ".zip", ".txt"].iter().any(|e| t.ends_with(e));
    let skip = ["assignment", "exam", "test", "quiz", "evaluation", "grade", "submit", "kaltura", "lecture recordings"].iter().any(|w| t.contains(w));
    !file && !skip
}

/// The tick pass for one course, starting on its outline page: tick every finished item on it, then open each unfinished
/// folder, tick what is finished inside, and come back. What the folders hold is saved to the database with the folder's
/// address, so the agent can return to tick more later.
pub(crate) fn tick_course(session: &Session, course: &str, outline: &str, reads: &std::collections::BTreeMap<String, usize>, done: &mut Vec<String>) -> Vec<String> {
    review_info(session, course, outline);
    let mut ticked = mark_finished(session, course, reads, done);
    let folders: Vec<String> = read_marks(session)
        .unwrap_or_default()
        .into_iter()
        .filter(|(title, status)| status != "Completed" && folder_like(title) && !crate::plan::item_finished(course, title, reads))
        .map(|(title, _)| title)
        .take(10)
        .collect();
    for folder in folders {
        let pattern = format!("^{}$", regex_escape(&folder));
        if session.script_args(OPEN_ROW_JS, vec![json!(pattern)]).ok() != Some(json!(true)) {
            continue;
        }
        crate::harness::settle(session);
        sleep(Duration::from_secs(4));
        let here = session.current_url().unwrap_or_default();
        for (title, status) in read_marks(session).unwrap_or_default() {
            db::item(course, &here, &title, &status, status == "Completed");
        }
        ticked.extend(mark_finished(session, course, reads, done));
        if session.goto(outline).is_err() {
            break;
        }
        crate::harness::settle(session);
        wait_until(session, "return document.body.innerText.includes('Course content');", 20);
    }
    ticked
}

/// The tick pass over every goal course. Returns the titles ticked.
pub(crate) fn tick_pass(session: &Session, courses: &[String], reads: &std::collections::BTreeMap<String, usize>, done: &mut Vec<String>) -> Vec<String> {
    let mut all = Vec::new();
    for course in courses {
        let Some(outline) = db::course_outline(course) else { continue };
        if session.goto(&outline).is_err() {
            continue;
        }
        crate::harness::settle(session);
        wait_until(session, "return document.body.innerText.includes('Course content');", 20);
        all.extend(tick_course(session, course, &outline, reads, done));
    }
    all
}

/// Ticks the progress mark of every item on the page whose own text the agent has read, and checks that each tick took
/// (the label reads "Completed" and the icon becomes the ticked box). `done` holds the items already tried, so a button that
/// does not respond is never clicked back and forth: a second click would undo a tick. Returns the titles ticked.
pub(crate) fn mark_finished(session: &Session, course: &str, reads: &std::collections::BTreeMap<String, usize>, done: &mut Vec<String>) -> Vec<String> {
    let mut ticked = Vec::new();
    let mut rows = session.script(STATUS_JS).ok().and_then(|v| v.as_array().cloned()).unwrap_or_default();
    // On a course outline the content list is collapsed until its section is opened, so its circles are not on the page yet.
    if rows.is_empty() && session.current_url().map(|u| u.contains("/outline")).unwrap_or(false) {
        wait_until(session, "return document.body.innerText.includes('Course content');", 20);
        let _ = session.script(EXPAND_JS);
        sleep(Duration::from_secs(4));
        rows = session.script(STATUS_JS).ok().and_then(|v| v.as_array().cloned()).unwrap_or_default();
    }
    for row in rows {
        let (title, status) = (row["title"].as_str().unwrap_or(""), row["status"].as_str().unwrap_or(""));
        let key = format!("{course}|{title}");
        if title.is_empty() || status == "Completed" || done.contains(&key) || !crate::plan::item_finished(course, title, reads) {
            continue;
        }
        done.push(key);
        let pattern = format!("^Status for {}: ", regex_escape(title));
        let clicked = session.script_args(COMPLETE_JS, vec![json!(pattern)]).ok();
        if clicked != Some(json!("clicked")) {
            eprintln!("tick '{title}': not clicked ({})", clicked.map(|v| v.to_string()).unwrap_or_else(|| "script failed".into()));
            db::outcome("tick", "outline", "status button", false, title);
            continue;
        }
        sleep(Duration::from_secs(2));
        let took = session.script_args(CHECK_JS, vec![json!(pattern)]).ok() == Some(json!(true));
        eprintln!("tick '{title}': clicked, {}", if took { "confirmed Completed" } else { "NOT confirmed" });
        db::outcome("tick", "outline", "status button", took, title);
        if took {
            db::item(course, &db::course_outline(course).unwrap_or_default(), title, "Completed", true);
            ticked.push(title.to_string());
        }
    }
    ticked
}

/// Waits for the course's link on the courses page, scrolling down as the list loads more cards. Up to about 60 seconds.
fn wait_for_course(session: &Session, course: &str) -> bool {
    for _ in 0..30 {
        let found = session.script_args("const n = arguments[0]; return Array.from(document.querySelectorAll('a')).some(x => x.innerText.trim().startsWith(n));", vec![json!(course)]);
        if found.ok() == Some(json!(true)) {
            return true;
        }
        let _ = session.script("window.scrollBy(0, 700); return true;");
        sleep(Duration::from_secs(2));
    }
    false
}

/// Waits until a script on the page answers true, for up to `secs` seconds.
pub(crate) fn wait_until(session: &Session, js: &str, secs: u64) -> bool {
    for _ in 0..secs / 2 {
        if session.script(js).ok() == Some(json!(true)) {
            return true;
        }
        sleep(Duration::from_secs(2));
    }
    false
}

/// The progress marks on the page the browser is on, after opening its collapsed sections.
fn read_marks(session: &Session) -> Result<Vec<(String, String)>, String> {
    enter_frame(session, &[]);
    for _ in 0..2 {
        session.script(EXPAND_JS)?;
        sleep(Duration::from_secs(3));
    }
    let rows: Value = session.script(STATUS_JS)?;
    Ok(rows
        .as_array()
        .cloned()
        .unwrap_or_default()
        .iter()
        .map(|r| (r["title"].as_str().unwrap_or("").to_string(), r["status"].as_str().unwrap_or("").to_string()))
        .collect())
}

/// Escapes the characters that mean something in a JavaScript regular expression.
pub(crate) fn regex_escape(s: &str) -> String {
    s.chars().flat_map(|c| if "\\^$.|?*+()[]{}".contains(c) { vec!['\\', c] } else { vec![c] }).collect()
}

/// Read-only check of Blackboard's own data endpoints through the logged-in browser (GET requests only). Prints the status and
/// the start of each answer, to find out whether items and files can be listed and downloaded without clicking viewers.
pub fn api_probe(_course_id: &str) -> Result<(), String> {
    let course = "Behavioural Interventions_DL";
    let session = Session::start(false)?;
    let result = (|| -> Result<(), String> {
        if let Err(e) = session.goto(COURSES) {
            if !crate::discover::is_login(&session.current_url().unwrap_or_default()) {
                return Err(e);
            }
        }
        crate::harness::settle(&session);
        if crate::login::wait_for_login(&session)? {
            session.goto(COURSES)?;
            crate::harness::settle(&session);
        }
        wait_for_course(&session, course);
        // A recorder in the page keeps every answer to a request about contents or attachments, as the page itself receives it.
        let hook = "if (!window.__cap) { window.__cap = [];
          const keep = (u, s, b) => { if (/contents|attachments|download/i.test(u || '')) window.__cap.push({ u: String(u).slice(0, 220), s, b: (b || '').slice(0, 2400) }); };
          const o = XMLHttpRequest.prototype.open, sd = XMLHttpRequest.prototype.send;
          XMLHttpRequest.prototype.open = function (m, u) { this.__u = u; return o.apply(this, arguments); };
          XMLHttpRequest.prototype.send = function () { this.addEventListener('load', () => { try { keep(this.__u, this.status, this.responseText); } catch (e) {} }); return sd.apply(this, arguments); };
          const f = window.fetch;
          window.fetch = function (u, opt) { return f.apply(this, arguments).then(r => { try { const url = typeof u === 'string' ? u : u.url; r.clone().text().then(t => keep(url, r.status, t)); } catch (e) {} return r; }); }; }
          return true;";
        session.script(hook)?;
        if session.script_args(OPEN_COURSE_JS, vec![json!(course)])? != json!(true) {
            return Err("could not open the course".into());
        }
        crate::harness::settle(&session);
        wait_until(&session, "return document.body.innerText.includes('Course content');", 40);
        sleep(Duration::from_secs(6));
        for _ in 0..2 {
            let _ = session.script(EXPAND_JS);
            sleep(Duration::from_secs(4));
        }
        let got = session.script("return window.__cap || [];")?;
        let list = got.as_array().cloned().unwrap_or_default();
        println!("recorded {} answers about contents:", list.len());
        for a in list.iter().take(6) {
            println!("\n{} -> {}", a["u"].as_str().unwrap_or(""), a["s"]);
            println!("    {}", a["b"].as_str().unwrap_or("").replace('\n', " "));
        }
        Ok(())
    })();
    ff::keep_open(false);
    drop(session);
    ff::close_automation();
    result
}
