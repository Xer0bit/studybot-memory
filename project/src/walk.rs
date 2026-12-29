//! Walks every open course on the Blackboard courses page. For each course it opens the course, reads what is on it,
//! has Jev label each link (study material, assessment or unsure), and writes one note per course under
//! knowledge/courses/. Assessments are labelled and listed, never opened.
use crate::discover::{self, PAGE_JS};
use crate::ff::Session;
use serde_json::{json, Value};
use std::fs;
use std::thread::sleep;
use std::time::Duration;

const COURSES: &str = "https://bb.uhasselt.be/ultra/course";
const MAX_ITEMS: usize = 80;

/// Course titles on the courses page (each course title is an H4).
const LIST_JS: &str = "return Array.from(document.querySelectorAll('h4')).map(h => h.innerText.trim()).filter(t => t);";

/// Clicks the course link whose text matches the title given as the first argument.
const CLICK_JS: &str = "const name = arguments[0];\n\
    const a = Array.from(document.querySelectorAll('a')).find(x => x.innerText.trim() === name);\n\
    if (a) { a.click(); return true; }\n\
    return false;";

pub fn walk() -> Result<(), String> {
    let session = Session::start(true)?;
    session.goto(COURSES)?;
    sleep(Duration::from_secs(6));
    let names: Vec<String> = session
        .script(LIST_JS)?
        .as_array()
        .cloned()
        .unwrap_or_default()
        .iter()
        .filter_map(|v| v.as_str().map(String::from))
        .collect();
    if names.is_empty() {
        return Err("no courses found on the courses page".into());
    }
    fs::create_dir_all("knowledge/courses").map_err(|e| e.to_string())?;

    let mut summary = Vec::new();
    for name in &names {
        session.goto(COURSES)?;
        sleep(Duration::from_secs(5));
        if session.script_args(CLICK_JS, vec![json!(name)])? != Value::Bool(true) {
            summary.push(format!("- {name}: could not open"));
            continue;
        }
        sleep(Duration::from_secs(6));
        let url = session.current_url()?;
        if discover::is_login(&url) {
            return Err(format!("not logged in: the course page sent us to {url}"));
        }
        let page = session.script(PAGE_JS)?;
        let text: String = page["text"].as_str().unwrap_or("").chars().take(4000).collect();
        let links = page["links"].as_array().cloned().unwrap_or_default();

        let mut lines = Vec::new();
        for link in links.iter().filter(|l| l["href"].as_str().map(|h| h.starts_with("http")).unwrap_or(false)).take(MAX_ITEMS) {
            let t = link["text"].as_str().unwrap_or("");
            let h = link["href"].as_str().unwrap_or("");
            let label = discover::judge_link(name, &url, &text, t, h);
            lines.push(format!("- [{label}] {t} - {h}"));
        }

        let slug: String = name.chars().map(|c| if c.is_ascii_alphanumeric() { c.to_ascii_lowercase() } else { '-' }).collect();
        let note = format!(
            "# {name}\n\nSource: {url}\n\nLabels come from Jev. `assessment` items are listed, never opened.\n\n{}\n",
            lines.join("\n")
        );
        fs::write(format!("knowledge/courses/{slug}.md"), note).map_err(|e| e.to_string())?;
        summary.push(format!("- {name}: {} items -> knowledge/courses/{slug}.md", lines.len()));
        println!("{name}: {} items", lines.len());
    }

    fs::write("knowledge/inventory.md", format!("# Inventory\n\n{}\n", summary.join("\n"))).map_err(|e| e.to_string())?;
    Ok(())
}
