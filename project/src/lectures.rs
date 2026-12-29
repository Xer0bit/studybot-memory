//! Which lectures are covered, so the agent never plays one twice. A lecture is covered when the bot played or transcribed
//! it, or when the student marked it as already watched. Key: the Kaltura entry id, or the lecture page address. The record
//! itself is in the database (db.rs).

/// The lecture's key. A gallery page lists many lectures, so it has none.
pub fn key(url: &str) -> Option<String> {
    if let Some(id) = url.split("/media/t/").nth(1).and_then(|r| r.split('/').next()) {
        return Some(id.to_string());
    }
    if url.contains("/lti/launchFrame") {
        return None;
    }
    Some(url.split('?').next().unwrap_or(url).to_string())
}

/// Who covered this lecture ("played", "transcribed" or "student"), or None when it still has to be played.
pub fn covered(url: &str) -> Option<String> {
    crate::db::lecture_by(&key(url)?)
}

/// The keys of every covered lecture, so a gallery click can skip them.
pub fn ids() -> Vec<String> {
    crate::db::lecture_ids()
}

pub fn mark(url: &str, course: &str, title: &str, by: &str) -> Result<(), String> {
    let Some(key) = key(url) else { return Ok(()) };
    crate::db::lecture_mark(&key, course, title, by)
}

/// One line per covered lecture.
pub fn list() -> Vec<String> {
    crate::db::lecture_list()
}
