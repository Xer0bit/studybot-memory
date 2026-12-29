//! Writes study notes from a saved text in code. The text is cut into chunks; each chunk gets one model call that returns one
//! note, and every note is checked before it is saved: its quote must be a real sentence of the chunk, its claims must be
//! supported by the chunk (a second model call), and it must not repeat an earlier note. This replaces the model-driven loop
//! of "read a part, get refused, read again", which spent most of the agent's steps and wrote few notes.
use crate::{db, harness, jev, llm, notify, plan};
use serde_json::{json, Value};
use std::fs;
use std::path::Path;

/// Characters of text per model call.
const CHUNK_CHARS: usize = 6000;
/// Long documents are skimmed: only the first chunks become notes (ponytail: raise it, or choose chunks by headings, if
/// the later parts of long documents turn out to matter).
const MAX_CHUNKS: usize = 6;
/// A text shorter than this is a menu or an empty page, not study material.
const MIN_CHARS: usize = 400;

const OUTPUT_RULES: &str = "You write ONE study note from the numbered sentences of one chunk of a text. Reply with only JSON: \
    {\"skip\": true or false, \"reason\": \"...\", \"title\": \"...\", \"quote_id\": number, \"markdown\": \"...\"}.\n\
    - Use only what the sentences say. Never add facts, numbers, names or examples that are not in them.\n\
    - quote_id is the number of the one sentence that best supports the note.\n\
    - markdown follows the note format above, without the first '# ...' title line and without the Source line (the system adds them). \
    Short bullets, written for a student reading on a phone. Keep the Review question.\n\
    - title names this chunk's specific topic and differs from every title in existing_notes.\n\
    - Set skip to true, with a reason, when the chunk has no study content (menus, navigation, greetings, filler, repeated words) \
    or when its topic is already covered by one of the existing_notes.";

const CHECK_SYSTEM: &str = "You check a study note against its source text. List every statement in the note that the source \
    does not clearly support: invented facts, numbers or names, and claims that go beyond the text. Reply with only JSON: \
    {\"unsupported\": [\"the exact line or phrase from the note\", ...]}. An empty list means the note is faithful to the source.";

/// Writes the notes for one saved text and records the text as processed. Returns how many notes were saved. An error means
/// the model could not be reached: the text is then left unprocessed, so it is tried again.
pub fn write_notes(course: &str, file: &str) -> Result<usize, String> {
    let path = harness::text_path(course, file);
    let text = clean_transcript(&fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?);
    let sentences = harness::split_sentences(&text);
    if text.chars().count() < MIN_CHARS || sentences.len() < 5 {
        db::text_mark(course, file, 0);
        return Ok(0);
    }
    let rules = fs::read_to_string("prompts/system.md").unwrap_or_default();
    let system = format!("{rules}\n\n## Output for this task\n{OUTPUT_RULES}");
    let mut saved = 0;
    for (start, end) in chunk_ranges(&sentences).into_iter().take(MAX_CHUNKS) {
        if note_for_chunk(course, &path.to_string_lossy(), &sentences, (start, end), &system)? {
            saved += 1;
        }
    }
    db::text_mark(course, file, saved);
    Ok(saved)
}

/// Consecutive sentence ranges of about CHUNK_CHARS characters each.
fn chunk_ranges(sentences: &[String]) -> Vec<(usize, usize)> {
    let (mut ranges, mut start, mut len) = (Vec::new(), 0, 0);
    for (i, s) in sentences.iter().enumerate() {
        len += s.chars().count();
        if len >= CHUNK_CHARS {
            ranges.push((start, i + 1));
            (start, len) = (i + 1, 0);
        }
    }
    if start < sentences.len() {
        ranges.push((start, sentences.len()));
    }
    ranges
}

/// One note for one chunk. Ok(false) means there was nothing worth saving (or it repeated an earlier note or failed the checks).
fn note_for_chunk(course: &str, source: &str, sentences: &[String], (start, end): (usize, usize), system: &str) -> Result<bool, String> {
    let listed: Vec<Value> = (start..end).map(|i| json!({ "id": i, "text": sentences[i] })).collect();
    let user = json!({ "course": course, "source": source, "existing_notes": db::note_titles(course), "sentences": listed }).to_string();
    let reply = llm::complete_notes(system, &user)?;
    let Ok(v) = jev::json_from(&reply) else { return Ok(false) };
    if v["skip"].as_bool().unwrap_or(false) {
        return Ok(false);
    }
    let (title, markdown) = (v["title"].as_str().unwrap_or("").trim(), v["markdown"].as_str().unwrap_or("").trim());
    let quote = v["quote_id"].as_u64().map(|i| i as usize).filter(|i| (start..end).contains(i)).map(|i| sentences[i].as_str());
    let Some(quote) = quote.filter(|q| q.chars().count() >= 20) else { return Ok(false) };
    if title.is_empty() || markdown.is_empty() {
        return Ok(false);
    }
    if let Some((old, _)) = db::similar_note(course, title, quote, markdown) {
        println!("note skipped: it repeats \"{old}\"");
        return Ok(false);
    }
    // Every claim has to be in the chunk: a second call lists unsupported statements, and those lines are dropped.
    let chunk_text = (start..end).map(|i| sentences[i].as_str()).collect::<Vec<_>>().join(". ");
    let Some(markdown) = supported(&chunk_text, markdown)? else { return Ok(false) };
    let markdown = flag_unfound_numbers(&chunk_text, &markdown);

    let mut title = title.to_string();
    let notes_dir = plan::course_folder(course).join("notes");
    while notes_dir.join(format!("{}.md", plan::slug(&title))).exists() {
        title.push_str(" II"); // never overwrite an earlier note that happens to share a title
    }
    let path = harness::save_note(course, &title, source, quote, &markdown)?;
    let _ = db::note_add(course, &title, &path, quote, &fs::read_to_string(&path).unwrap_or_default());
    notify::file(&format!("📝 New note · {course} · {title}"), Path::new(&path));
    Ok(true)
}

/// The note without the lines that carry statements the source does not support. None when too little is left to be a note.
fn supported(source: &str, markdown: &str) -> Result<Option<String>, String> {
    let reply = llm::complete_notes(CHECK_SYSTEM, &json!({ "source": source, "note": markdown }).to_string())?;
    let bad: Vec<String> = jev::json_from(&reply)
        .ok()
        .and_then(|v| v["unsupported"].as_array().cloned())
        .map(|a| a.iter().filter_map(|x| x.as_str().map(|s| s.trim().to_string())).filter(|s| !s.is_empty()).collect())
        .unwrap_or_default();
    if bad.is_empty() {
        return Ok(Some(markdown.to_string()));
    }
    let kept: Vec<&str> = markdown.lines().filter(|line| !bad.iter().any(|b| line.contains(b.as_str()))).collect();
    let bullets = kept.iter().filter(|l| l.trim_start().starts_with("- ")).count();
    Ok(if bullets >= 3 { Some(kept.join("\n")) } else { None })
}

/// Speech-to-text invents words in silence ("you", "you", "you") and repeats lines. Those are removed before notes are written,
/// so the model never sees text nobody said.
fn clean_transcript(text: &str) -> String {
    let mut out: Vec<&str> = Vec::new();
    for line in text.lines().map(str::trim).filter(|l| !l.is_empty()) {
        let bare = line.trim_matches(|c: char| !c.is_alphanumeric()).to_lowercase();
        if bare == "you" || out.last() == Some(&line) {
            continue;
        }
        out.push(line);
    }
    out.join("\n")
}

/// The numbers in a piece of text that matter as facts: two digits or more, or with a decimal part ("1.5", "30", "850").
fn numbers(s: &str) -> Vec<String> {
    let mut found = Vec::new();
    let mut cur = String::new();
    for c in s.chars().chain(std::iter::once(' ')) {
        if c.is_ascii_digit() || ((c == '.' || c == ',') && !cur.is_empty()) {
            cur.push(c);
        } else {
            let n = cur.trim_end_matches(['.', ',']).to_string();
            if n.chars().filter(|c| c.is_ascii_digit()).count() >= 2 || n.contains(['.', ',']) {
                found.push(n);
            }
            cur.clear();
        }
    }
    found
}

/// A number in the note that is not in the source is not stated as fact: the line is marked UNCLEAR so the student checks it.
fn flag_unfound_numbers(source: &str, markdown: &str) -> String {
    let squash = |s: &str| s.split_whitespace().collect::<Vec<_>>().join(" ").to_lowercase();
    let source = squash(source);
    markdown
        .lines()
        .map(|line| {
            let missing: Vec<String> = numbers(line).into_iter().filter(|n| !source.contains(n.as_str())).collect();
            if missing.is_empty() || line.contains("UNCLEAR") {
                line.to_string()
            } else {
                format!("{line} UNCLEAR: {} is not in the source text", missing.join(", "))
            }
        })
        .collect::<Vec<_>>()
        .join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn transcript_noise_is_removed() {
        let raw = "you\nyou\nI am sorry about the delay\nI am sorry about the delay\nYou.\nwe continue with sensors";
        assert_eq!(clean_transcript(raw), "I am sorry about the delay\nwe continue with sensors");
    }

    #[test]
    fn numbers_not_in_the_source_are_flagged() {
        let source = "Microwave frequency is 1 GHz to 30 GHz and loops are 1.5m x 1.5m.";
        let note = "- Frequency is 1 GHz to 30 GHz.\n- Range is up to 850 m.\n- Loops are 1.5m wide.";
        let out = flag_unfound_numbers(source, note);
        let lines: Vec<&str> = out.lines().collect();
        assert_eq!(lines[0], "- Frequency is 1 GHz to 30 GHz.");
        assert!(lines[1].contains("UNCLEAR") && lines[1].contains("850"), "invented number must be flagged: {}", lines[1]);
        assert_eq!(lines[2], "- Loops are 1.5m wide.");
    }

    /// Chunks cover every sentence once, in order.
    #[test]
    fn chunks_cover_the_text() {
        let sentences: Vec<String> = (0..40).map(|i| format!("{i} {}", "word ".repeat(60))).collect();
        let ranges = chunk_ranges(&sentences);
        assert!(ranges.len() > 1);
        assert_eq!(ranges.first().unwrap().0, 0);
        assert_eq!(ranges.last().unwrap().1, sentences.len());
        assert!(ranges.windows(2).all(|w| w[0].1 == w[1].0));
    }
}
