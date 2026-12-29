//! Progress messages for the student: a desktop notification, and a phone push through ntfy when NTFY_TOPIC is set in .env.
//! NTFY_SERVER (default https://ntfy.sh) can point at your own ntfy server.
use std::process::Command;
use std::time::Duration;

/// Remote messages: a phone push when NTFY_TOPIC is set, and a Discord channel message when DISCORD_WEBHOOK is set.
/// Each one is skipped when its setting is missing.
pub fn push(message: &str) {
    let agent = ureq::AgentBuilder::new().timeout(Duration::from_secs(10)).build();
    if let Ok(topic) = std::env::var("NTFY_TOPIC") {
        let server = std::env::var("NTFY_SERVER").unwrap_or_else(|_| "https://ntfy.sh".into());
        let _ = agent.post(&format!("{server}/{topic}")).set("Title", "StudyBot").send_string(message);
    }
    if let Ok(hook) = std::env::var("DISCORD_WEBHOOK") {
        // Discord allows 2000 characters, and no mentions so a log line can never ping anyone.
        let text: String = message.chars().take(1900).collect();
        let _ = agent.post(&hook).send_json(serde_json::json!({ "username": "StudyBot", "content": text, "allowed_mentions": { "parse": [] } }));
    }
}

/// A message with a file attached (a finished note), so the study material itself reaches the student's Discord channel.
/// Runs on its own thread. Files over 8 MB are not attached; the message still goes out.
pub fn file(message: &str, path: &std::path::Path) {
    let (message, path) = (message.to_string(), path.to_path_buf());
    std::thread::spawn(move || {
        desktop(&message);
        let (Ok(hook), Ok(bytes)) = (std::env::var("DISCORD_WEBHOOK"), std::fs::read(&path)) else { return push(&message) };
        if bytes.len() > 8_000_000 {
            return push(&message);
        }
        let name = path.file_name().map(|n| n.to_string_lossy().replace('"', "")).unwrap_or_else(|| "note.md".into());
        let boundary = "----studybot7f3a9c1e";
        let payload = serde_json::json!({ "username": "StudyBot", "content": message.chars().take(1900).collect::<String>(), "allowed_mentions": { "parse": [] } });
        let mut body = format!(
            "--{boundary}\r\nContent-Disposition: form-data; name=\"payload_json\"\r\nContent-Type: application/json\r\n\r\n{payload}\r\n--{boundary}\r\nContent-Disposition: form-data; name=\"files[0]\"; filename=\"{name}\"\r\nContent-Type: text/markdown\r\n\r\n"
        )
        .into_bytes();
        body.extend(bytes);
        body.extend(format!("\r\n--{boundary}--\r\n").into_bytes());
        let agent = ureq::AgentBuilder::new().timeout(Duration::from_secs(30)).build();
        match agent.post(&hook).set("Content-Type", &format!("multipart/form-data; boundary={boundary}")).send_bytes(&body) {
            Ok(r) => eprintln!("discord: note sent ({})", r.status()),
            Err(e) => eprintln!("discord: could not send the note: {e}"),
        }
    });
}

/// Desktop notification plus phone push. Runs on its own thread, so a slow network never stalls the agent.
pub fn send(message: &str) {
    let message = message.to_string();
    std::thread::spawn(move || {
        desktop(&message);
        push(&message);
    });
}

/// A desktop notification where the system has one (Linux). On Windows the message goes to Discord and the console instead.
pub fn desktop(message: &str) {
    if cfg!(not(windows)) {
        let _ = Command::new("notify-send").args(["StudyBot", message]).status();
    }
}
