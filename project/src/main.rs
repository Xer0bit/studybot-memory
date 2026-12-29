//! studybot: syllabus, lecture transcripts, notes and todos, driven by a durable queue.
//!
//!   studybot run                       always-on worker: runs queued tasks, scans folders for new work, sleeps when idle
//!   studybot status                    counts and recent tasks
//!   studybot enqueue <kind> <arg>      kind = syllabus | transcribe | notes
//!   studybot syllabus <url>            one-off: course page text to syllabus/raw.txt
//!   studybot transcribe <video>        one-off: ffmpeg audio, then whisper; writes transcripts/<stem>.txt
//!   studybot notes <transcript.txt>    one-off: LLM writes notes/<stem>.md and updates knowledge/index.md
//!   studybot todo add <text> | list    checklist in todo.md
//!
//! Drop lecture videos into lectures/ and the worker picks them up. Env: OPENROUTER_API_KEY and STUDYBOT_MODEL (notes),
//! STUDYBOT_WHISPER (optional whisper binary, default `whisper`).
mod daemon;
mod db;
mod discover;
mod ff;
mod harness;
mod jev;
mod ledger;
mod lectures;
mod llm;
mod login;
mod plan;
mod memory;
mod note_pipeline;
mod notify;
mod walk;
mod state;
mod sync;
mod tools;
mod trace;
mod vector;

use dsx::agent::{self, Cfg};
use dsx::browser;
use serde_json::json;
use state::{State, Task, STATE_FILE};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::thread;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

const IDLE_SLEEP: Duration = Duration::from_secs(60);
const DEFAULT_GOAL: &str = "Cover these open courses: Behavioural Interventions_DL, Intelligent Solutions in Transportation_DL, \
    Sustainable Transportation Policy_DL, Transport Infrastructure_DL. For each course, collect its study material (handbook, \
    notes, presentations, lecture videos), skim long documents for the key ideas, and write concise exam-preparation notes. \
    Do not open or attempt exams, tests or assignments.";
/// DeepSeek's own model, the same one the dsx harness uses.
const DEFAULT_MODEL: &str = "deepseek-flash";
const VIDEO_EXT: [&str; 4] = ["mp4", "mkv", "webm", "mov"];

fn main() {
    if let Err(e) = run() {
        eprintln!("studybot: {e}");
        std::process::exit(1);
    }
}

pub const COURSES_URL: &str = "https://bb.uhasselt.be/ultra/course";

/// Run from the program's own folder when it holds the prompts, so a double-click or a shortcut finds .env and knowledge/.
fn enter_app_folder() {
    if let Some(dir) = std::env::current_exe().ok().and_then(|e| e.parent().map(Path::to_path_buf)) {
        if dir.join("prompts").is_dir() {
            let _ = std::env::set_current_dir(dir);
        }
    }
}

/// What double-clicking the program does: ask for the browser, open the portal, wait for the login, then study.
fn interactive() -> Result<(), String> {
    println!("StudyBot: your study agent for the UHasselt courses\n");
    let browser = ff::kind();
    println!("Opening {}. Log in to the portal when it asks; StudyBot takes over once you are in.\n", browser.label());
    let result = harness::run(DEFAULT_GOAL, COURSES_URL, 400);
    if cfg!(windows) {
        println!("\nPress Enter to close this window.");
        let _ = std::io::stdin().read_line(&mut String::new());
    }
    result
}

fn run() -> Result<(), String> {
    enter_app_folder();
    tools::add_to_path();
    load_dotenv(Path::new(".env"));
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.iter().map(String::as_str).collect::<Vec<_>>().as_slice() {
        [] => interactive(),
        ["write-notes", course, file] => note_pipeline::write_notes(course, file).map(|n| println!("{n} notes written")),
        ["api-probe", id] => {
            ff::kind();
            sync::api_probe(id)
        }
        ["learned"] => {
            db::backfill_from_ledger();
            println!("{:<13} {:<9} {:<44} {:>6}  {}", "what", "where", "action", "worked", "rate");
            for (kind, situation, action, ok, total) in db::playbook() {
                println!("{kind:<13} {situation:<9} {:<44} {ok:>3}/{total:<3}  {:>3}%", action.chars().take(44).collect::<String>(), 100 * ok / total.max(1));
            }
            Ok(())
        }
        ["stop"] => {
            ff::close_automation();
            println!("The automated browser and its driver are stopped.");
            Ok(())
        }
        ["browser-test"] => {
            let s = ff::Session::start(std::env::var("STUDYBOT_HEADLESS").is_ok())?;
            s.goto("https://example.com")?;
            println!("{} opened: {}", ff::kind().label(), s.script("return document.title;")?);
            ff::keep_open(false);
            drop(s);
            ff::close_automation();
            Ok(())
        }
        ["run"] => worker(),
        ["status"] => status(),
        ["enqueue", kind, arg] => enqueue(kind, arg),
        ["syllabus", url] => syllabus(url),
        ["transcribe", video] => transcribe(Path::new(video)),
        ["notes", txt] => notes(Path::new(txt)),
        ["login"] => login::login(),
        ["discover", url] => discover::discover(url),
        ["walk"] => walk::walk(),
        ["video", course, url] => harness::test_video(course, url),
        ["play", url] => harness::test_play(url),
        ["probe", url] => harness::probe(url),
        ["covered", course, lecture, title @ ..] => lectures::mark(lecture, course, &title.join(" "), "student"),
        ["sync"] => {
            ff::kind();
            sync::sync(&plan::goal_courses(DEFAULT_GOAL))
        }
        ["progress"] => {
            let courses = plan::goal_courses(DEFAULT_GOAL);
            db::sync_notes(&courses);
            print!("{}", db::report(&courses)?);
            Ok(())
        }
        ["lectures"] => {
            lectures::list().iter().for_each(|l| println!("{l}"));
            Ok(())
        }
        ["notify-test", file] => {
            notify::file("📝 Test note from StudyBot (attached)", Path::new(file));
            thread::sleep(Duration::from_secs(5)); // the upload runs on its own thread
            Ok(())
        }
        ["notify-test"] => {
            notify::send("StudyBot test: if you can read this, progress messages work.");
            thread::sleep(Duration::from_secs(3)); // the message is sent on its own thread
            Ok(())
        }
        ["report"] => report(),
        ["start"] | ["daemon"] => {
            ff::kind();
            daemon::run(DEFAULT_GOAL, COURSES_URL)
        }
        ["ingest", course, path] => harness::ingest(course, Path::new(path)),
        ["agent", url] => {
            ff::kind();
            harness::run(DEFAULT_GOAL, url, 400)
        }
        ["agent", url, goal] => {
            ff::kind();
            harness::run(goal, url, 400)
        }
        ["login-firefox"] => login::firefox_login(None),
        ["import-firefox", folder] => login::import_firefox(folder).map(|_| ()),
        ["login-firefox", name] => login::firefox_login(Some(name)),
        ["index", file] => index_cmd(Path::new(file)),
        ["search", rest @ ..] if !rest.is_empty() => search_cmd(&rest.join(" ")),
        ["todo", "add", rest @ ..] if !rest.is_empty() => todo_add(&rest.join(" ")),
        ["todo", "list"] => todo_list(),
        _ => Err("usage: studybot run | status | enqueue <kind> <arg> | syllabus <url> | transcribe <video> | notes <transcript> | todo add <text> | todo list".into()),
    }
}

/// The always-on loop. Each step saves state first, so a restart resumes from the queue, not from memory.
/// Failures are recorded on the task and retried later; they never stop the loop.
fn worker() -> Result<(), String> {
    println!("studybot worker started");
    loop {
        let mut st = State::load(Path::new(STATE_FILE))?;
        scan_folders(&mut st);
        match st.take() {
            Some(task) => {
                st.save(Path::new(STATE_FILE))?;
                println!("running #{} {} {}", task.id, task.kind, task.arg);
                let result = execute(&task);
                match &result {
                    Ok(()) => println!("done #{}", task.id),
                    Err(e) => eprintln!("failed #{}: {e}", task.id),
                }
                st.finish(task.id, result);
                st.save(Path::new(STATE_FILE))?;
            }
            None => {
                st.save(Path::new(STATE_FILE))?;
                thread::sleep(IDLE_SLEEP);
            }
        }
    }
}

fn execute(task: &Task) -> Result<(), String> {
    match task.kind.as_str() {
        "syllabus" => syllabus(&task.arg),
        "transcribe" => transcribe(Path::new(&task.arg)),
        "notes" => notes(Path::new(&task.arg)),
        other => Err(format!("unknown task kind {other}")),
    }
}

/// Queue work the folders already imply: new videos need transcripts, new transcripts need notes.
/// A task already in the queue (in any state) is never added twice.
fn scan_folders(st: &mut State) {
    let queued = |st: &State, kind: &str, arg: &str| st.queue.iter().any(|t| t.kind == kind && t.arg == arg);
    for path in list("lectures") {
        let is_video = path.extension().and_then(|e| e.to_str()).map(|e| VIDEO_EXT.contains(&e)).unwrap_or(false);
        let arg = path.to_string_lossy().into_owned();
        if is_video && !queued(st, "transcribe", &arg) {
            st.enqueue("transcribe", &arg);
        }
    }
    for path in list("transcripts") {
        if path.extension().and_then(|e| e.to_str()) != Some("txt") { continue; }
        let stem = path.file_stem().unwrap_or_default().to_string_lossy().into_owned();
        let arg = path.to_string_lossy().into_owned();
        if !Path::new(&format!("notes/{stem}.md")).exists() && !queued(st, "notes", &arg) {
            st.enqueue("notes", &arg);
        }
    }
}

fn list(dir: &str) -> Vec<PathBuf> {
    fs::read_dir(dir).map(|rd| rd.filter_map(|e| e.ok().map(|e| e.path())).collect()).unwrap_or_default()
}

fn enqueue(kind: &str, arg: &str) -> Result<(), String> {
    if !["syllabus", "transcribe", "notes"].contains(&kind) {
        return Err(format!("unknown kind {kind}"));
    }
    let mut st = State::load(Path::new(STATE_FILE))?;
    let id = st.enqueue(kind, arg);
    st.save(Path::new(STATE_FILE))?;
    println!("queued #{id} {kind} {arg}");
    Ok(())
}

fn status() -> Result<(), String> {
    let st = State::load(Path::new(STATE_FILE))?;
    let (pending, done, failed) = st.counts();
    println!("pending {pending}  done {done}  failed {failed}");
    for t in st.queue.iter().rev().take(10) {
        let err = t.error.as_deref().map(|e| format!("  ({e})")).unwrap_or_default();
        println!("#{:<4} {:<10} {:<8} {}{}", t.id, t.kind, format!("{:?}", t.status).to_lowercase(), t.arg, err);
    }
    Ok(())
}

/// Course page text via the harness browser. Headless Chromium has none of your login cookies, so pages behind SSO
/// will show the login screen; a logged-in profile is the next step.
fn syllabus(url: &str) -> Result<(), String> {
    browser::run("navigate", &json!({ "url": url }), "studybot")?;
    let text = browser::run("snapshot", &json!({}), "studybot")?;
    save("syllabus/raw.txt", &text)?;
    println!("saved syllabus/raw.txt ({} bytes)", text.len());
    Ok(())
}

/// Audio extraction and transcription. ffmpeg writes 16 kHz mono WAV; `whisper` writes a .txt next to it.
fn transcribe(video: &Path) -> Result<(), String> {
    let stem = video.file_stem().ok_or("bad video path")?.to_string_lossy().into_owned();
    let out_dir = PathBuf::from("transcripts");
    fs::create_dir_all(&out_dir).map_err(|e| e.to_string())?;
    let wav = out_dir.join(format!("{stem}.wav"));
    let ff = Command::new(tools::path("ffmpeg"))
        .args(["-y", "-loglevel", "error", "-i"]).arg(video)
        .args(["-vn", "-ac", "1", "-ar", "16000"]).arg(&wav)
        .status().map_err(|e| format!("ffmpeg: {e}"))?;
    if !ff.success() { return Err("ffmpeg failed".into()); }
    let whisper = tools::path("whisper");
    let w = Command::new(&whisper)
        .arg(&wav).args(["--model", "small", "--output_format", "txt", "--output_dir"]).arg(&out_dir)
        .status().map_err(|e| format!("{whisper}: {e} (install openai-whisper or set STUDYBOT_WHISPER)"))?;
    if !w.success() { return Err("whisper failed".into()); }
    fs::remove_file(&wav).ok();
    println!("transcript: {}", out_dir.join(format!("{stem}.txt")).display());
    Ok(())
}

/// Notes from one transcript or syllabus file, then one line in knowledge/index.md so the bot's own record of
/// what it has covered grows with every finished lecture. The LLM goes through OpenRouter via DSX_API_BASE.
fn notes(txt: &Path) -> Result<(), String> {
    let key = String::new(); // embeddings are off: only DeepSeek and Jev are used
    let deepseek = llm::key()?;
    std::env::set_var("DSX_API_BASE", "https://api.deepseek.com");
    let body = fs::read_to_string(txt).map_err(|e| format!("{}: {e}", txt.display()))?;
    let model = model_for(&body);
    println!("model: {model}");
    let cfg = Cfg { key: deepseek, model, ..Cfg::default() };
    let system = fs::read_to_string("prompts/system.md").map_err(|e| format!("prompts/system.md: {e}"))?;
    // Only the chunks most related to this material go in, not the whole history.
    let related = vector::search(&key, &body.chars().take(1000).collect::<String>(), 3).unwrap_or_default();
    let mut user = body.clone();
    if !related.is_empty() {
        user.push_str("\n\n---\nRelated earlier material from the knowledge base (use for links, do not copy):\n");
        for (_, e) in &related {
            user.push_str(&format!("\n[{}]\n{}\n", e.source, e.text));
        }
    }
    let md = agent::oneshot(&cfg, &system, &user)?;
    let stem = txt.file_stem().ok_or("bad path")?.to_string_lossy().into_owned();
    let note = format!("notes/{stem}.md");
    save(&note, &md)?;
    if let Err(e) = vector::index_file(&key, Path::new(&note)) {
        eprintln!("indexing {note} failed: {e}");
    }
    let line = format!("- {stem}: notes/{stem}.md (written {})\n", unix_day());
    let mut index = fs::read_to_string("knowledge/index.md").unwrap_or_else(|_| "# Knowledge index\n\n".into());
    index.push_str(&line);
    save("knowledge/index.md", &index)?;
    println!("notes: notes/{stem}.md");
    Ok(())
}

/// The DeepSeek model for these notes. DeepSeek itself judges whether the material is hard; hard material uses
/// STUDYBOT_MODEL_DEEP when that is set. Any failure keeps the default model.
fn model_for(body: &str) -> String {
    let cheap = std::env::var("STUDYBOT_MODEL").ok().filter(|m| !m.is_empty()).unwrap_or_else(|| DEFAULT_MODEL.into());
    let deep = std::env::var("STUDYBOT_MODEL_DEEP").ok().filter(|m| !m.is_empty()).unwrap_or_else(|| cheap.clone());
    let request = format!("Write study notes for a university lecture transcript of {} words. Reply with only JSON: {{\"level\": \"light\" or \"deep\"}}. Use deep only for hard, dense or ambiguous material.", body.split_whitespace().count());
    match llm::complete("You pick how much reasoning a model needs. Reply with only JSON.", &request).and_then(|r| jev::json_from(&r)) {
        Ok(v) if v["level"] == "deep" => deep,
        _ => cheap,
    }
}

/// Read KEY=VALUE lines from .env into the environment, without overriding variables that are already set.
fn load_dotenv(path: &Path) {
    let Ok(text) = fs::read_to_string(path) else { return };
    for line in text.lines().map(str::trim).filter(|l| !l.is_empty() && !l.starts_with('#')) {
        if let Some((k, v)) = line.split_once('=') {
            let v = v.trim().trim_matches('"').trim_matches('\'');
            if std::env::var_os(k.trim()).is_none() {
                std::env::set_var(k.trim(), v);
            }
        }
    }
}

fn index_cmd(file: &Path) -> Result<(), String> {
    let key = openrouter_key()?;
    let n = vector::index_file(&key, file)?;
    println!("indexed {} ({n} chunks)", file.display());
    Ok(())
}

fn search_cmd(query: &str) -> Result<(), String> {
    let key = openrouter_key()?;
    for (score, e) in vector::search(&key, query, 5)? {
        let snippet: String = e.text.chars().take(160).collect::<String>().replace('\n', " ");
        println!("{score:.3}  {}  {snippet}", e.source);
    }
    Ok(())
}

fn openrouter_key() -> Result<String, String> {
    std::env::var("OPENROUTER_API_KEY").or_else(|_| std::env::var("OPEN_ROUTER_API"))
        .map_err(|_| "set OPEN_ROUTER_API (or OPENROUTER_API_KEY) in .env".into())
}

fn todo_add(text: &str) -> Result<(), String> {
    let mut body = fs::read_to_string("todo.md").unwrap_or_default();
    body.push_str(&format!("- [ ] {text}\n"));
    save("todo.md", &body)?;
    println!("added: {text}");
    Ok(())
}

fn todo_list() -> Result<(), String> {
    print!("{}", fs::read_to_string("todo.md").unwrap_or_else(|_| "no todos yet\n".into()));
    Ok(())
}

/// Days since the Unix epoch, for a date without a date crate.
fn unix_day() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs() / 86_400).unwrap_or(0)
}

/// Write a file, creating its folder first.
fn save(path: &str, body: &str) -> Result<(), String> {
    if let Some(dir) = Path::new(path).parent() {
        fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    }
    fs::write(path, body).map_err(|e| format!("{path}: {e}"))
}

/// Real progress per course, from the saved files, plus what the action ledger shows worked and failed.
fn report() -> Result<(), String> {
    let (reads, _) = harness::progress();
    for course in plan::goal_courses(DEFAULT_GOAL) {
        let folder = plan::course_folder(&course);
        let count = |sub: &str| fs::read_dir(folder.join(sub)).map(|rd| rd.flatten().count()).unwrap_or(0);
        let items = plan::outline(&course);
        let visited = items.iter().filter(|i| i.visited).count();
        let skipped = items.iter().filter(|i| i.skip).count();
        println!("== {course}");
        println!("   outline: {} items, {} visited, {} skipped (assessments)", items.len(), visited, skipped);
        println!("   files {}  texts {}  audio {}  notes {}", count("files"), count("text"), count("audio"), count("notes"));
        for st in plan::stages(&course, &reads) {
            let next = if st.next.is_empty() { String::new() } else { format!(" - {}", st.next) };
            println!("   [{}] {}{}", match st.status { "done" => "x", "failed" => "!", _ => " " }, st.name, next);
        }
    }
    let entries = ledger::recent(usize::MAX / 2);
    let mut worked = std::collections::BTreeMap::new();
    let mut failed = std::collections::BTreeMap::new();
    for e in &entries {
        let action = e["action"].as_str().unwrap_or("?").to_string();
        let result = e["result"].as_str().unwrap_or("").to_lowercase();
        let bad = ["no ", "not ", "failed", "blocked", "could not", "rejected", "not valid", "not in the text"].iter().any(|w| result.contains(w));
        if bad { *failed.entry(action).or_insert(0) += 1 } else { *worked.entry(action).or_insert(0) += 1 }
    }
    println!("== actions in the ledger: {}", entries.len());
    for (a, n) in &worked {
        println!("   worked  {a}: {n}");
    }
    for (a, n) in &failed {
        println!("   failed  {a}: {n}");
    }
    println!("== suggestions");
    if failed.get("video").copied().unwrap_or(0) > 0 {
        println!("   - Videos: no stream was found in the page. Download the lecture file by hand and drop it in the course's audio folder, or give me the direct media address.");
    }
    if failed.get("save_note").copied().unwrap_or(0) > worked.get("save_note").copied().unwrap_or(0) {
        println!("   - Notes: most note attempts fail the quote check. Notes need a citable sentence from a text the agent has read.");
    }
    println!("   - Exam preparation: review each note against its source text before you rely on it.");
    println!("   - Portal completion: check it yourself after watching the lectures. The agent does not mark anything complete on the portal.");
    Ok(())
}
