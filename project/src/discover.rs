//! Reads one course page in the saved browser profile, lists its links, and asks Jev, for each link, whether it is
//! study material or an assessment. Jev decides; the bot only files the answer into knowledge/inventory.md.
//! Assessments are only classified, never opened or completed.
use crate::ff::Session;
use crate::jev;
use serde_json::json;
use std::fs;
use std::path::Path;

const INVENTORY: &str = "knowledge/inventory.md";
const MAX_LINKS: usize = 60;
/// Jev's probability needed before we call something study material. Anything below it is "unsure", for you to read.
const STUDY_SCORE: f64 = 0.6;
const ASSESSMENT_SCORE: f64 = 0.5;
const JUDGE_SYSTEM: &str = "You classify one link on a university course page. Reply with only a JSON object: \
    {\"study\": p, \"assessment\": p}, where p is 0 to 1. study = a handbook, reading, notes, slides, a presentation or a \
    lecture video the student learns from. assessment = an exam, test, quiz, assignment or other graded task.";

pub const PAGE_JS: &str = r#"return (() => ({
  title: document.title,
  url: location.href,
  text: (document.body ? document.body.innerText : '').replace(/\n{3,}/g, '\n\n').slice(0, 4000),
  links: Array.from(document.querySelectorAll('a[href]')).map(a => ({
    text: (a.innerText || a.getAttribute('aria-label') || '').trim().slice(0, 120),
    href: a.href
  })).filter(l => l.text && l.href.startsWith('http'))
}))();"#;

pub fn discover(url: &str) -> Result<(), String> {
    let session = Session::start(true)?;
    session.goto(url)?;
    let page = session.script(PAGE_JS)?;
    let now = session.current_url()?;
    if is_login(&now) {
        return Err(format!("not logged in: the page sent us to {now}. Run `studybot login-firefox` or `import-firefox` again."));
    }
    println!("page: {} ({})", page["title"].as_str().unwrap_or(""), now);

    let page_text: String = page["text"].as_str().unwrap_or("").chars().take(4000).collect();
    let links = page["links"].as_array().cloned().unwrap_or_default();

    let mut lines = Vec::new();
    for link in links.iter().take(MAX_LINKS) {
        let text = link["text"].as_str().unwrap_or("");
        let href = link["href"].as_str().unwrap_or("");
        let label = judge_link(page["title"].as_str().unwrap_or(""), &now, &page_text, text, href);
        lines.push(format!("- [{label}] {text} - {href}"));
    }
    write_inventory(url, &lines)?;
    println!("wrote {INVENTORY} ({} items)", lines.len());
    Ok(())
}

/// True when a URL is a login or single-sign-on page, meaning the saved session has expired.
pub fn is_login(url: &str) -> bool {
    let lower = url.to_lowercase();
    lower.contains("login") || lower.contains("sso") || lower.contains("idp.")
}

/// Jev's label for one link on a page: "study", "assessment" or "unsure".
pub fn judge_link(page_title: &str, page_url: &str, page_text: &str, text: &str, href: &str) -> &'static str {
    let state = json!({ "page": { "title": page_title, "url": page_url, "text": page_text },
                        "item": { "text": text, "href": href } });
    let questions = [
        jev::Question {
            name: "study",
            ask: "Is this item study material a student learns from: a handbook, reading, notes, slides, a presentation or a lecture video?",
            yes: "Study material to learn from",
            no: "Something else",
        },
        jev::Question {
            name: "assessment",
            ask: "Is this item an exam, test, quiz, assignment or other graded task the student has to complete?",
            yes: "An assessment or graded task",
            no: "Not an assessment",
        },
    ];
    match jev::native_ask(&state, &questions) {
        Ok(s) => {
            let study = s.get("study").copied().unwrap_or(0.0);
            let assess = s.get("assessment").copied().unwrap_or(0.0);
            if assess >= ASSESSMENT_SCORE { "assessment" } else if study >= STUDY_SCORE { "study" } else { "unsure" }
        }
        Err(e) => {
            eprintln!("jev: {e}");
            "unsure"
        }
    }
}

fn write_inventory(source: &str, lines: &[String]) -> Result<(), String> {
    let mut body = format!("# Inventory\n\nSource page: {source}\n\nLabels come from Jev. `assessment` items are not opened.\n\n");
    body.push_str(&lines.join("\n"));
    body.push('\n');
    if let Some(dir) = Path::new(INVENTORY).parent() {
        fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    }
    fs::write(INVENTORY, body).map_err(|e| format!("{INVENTORY}: {e}"))
}
