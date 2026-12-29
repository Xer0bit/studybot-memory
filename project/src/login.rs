//! Visible browser with a saved profile. You log in yourself once; later runs reuse the same cookies, so the bot never
//! handles your password. The profile folder holds session cookies: keep it private (it is git-ignored).
use headless_chrome::protocol::cdp::Network;
use headless_chrome::{Browser, LaunchOptionsBuilder};
use std::io::BufRead;
use std::path::PathBuf;

pub const PROFILE_DIR: &str = "browser-profile";
const START_URL: &str = "https://www.uhasselt.be/en";

/// Opens Firefox so you can pick a profile (or create one) and log in there. With no name, Firefox shows its profile picker.
pub fn firefox_login(profile: Option<&str>) -> Result<(), String> {
    let mut cmd = std::process::Command::new("firefox");
    cmd.arg("--no-remote");
    match profile {
        Some(name) => { cmd.args(["-P", name]); }
        None => { cmd.arg("--ProfileManager"); }
    }
    cmd.spawn().map_err(|e| format!("could not start firefox: {e}"))?;
    println!("Firefox is open. Pick your StudyBot profile (or create one), log in to UHasselt, then close Firefox.");
    Ok(())
}

/// Copies the UHasselt/Toledo cookies from a Firefox profile folder into the bot's own browser profile.
/// The cookie database is copied first (Firefox keeps it locked while running), and the copy is deleted afterwards.
pub fn import_firefox(profile_folder: &str) -> Result<usize, String> {
    let src = PathBuf::from(profile_folder);
    let tmp = PathBuf::from(PROFILE_DIR).join("ff-copy");
    std::fs::create_dir_all(&tmp).map_err(|e| e.to_string())?;
    let db = tmp.join("cookies.sqlite");
    std::fs::copy(src.join("cookies.sqlite"), &db).map_err(|e| format!("cookies.sqlite: {e}"))?;
    if src.join("cookies.sqlite-wal").exists() {
        std::fs::copy(src.join("cookies.sqlite-wal"), tmp.join("cookies.sqlite-wal")).map_err(|e| e.to_string())?;
    }
    let script = "import sqlite3,json,sys\n\
        c=sqlite3.connect(sys.argv[1])\n\
        rows=c.execute(\"select name,value,host,path,expiry,isSecure,isHttpOnly from moz_cookies where host like '%uhasselt%' or host like '%toledo%'\").fetchall()\n\
        print(json.dumps([{'name':r[0],'value':r[1],'domain':r[2],'path':r[3],'expires':r[4],'secure':bool(r[5]),'http_only':bool(r[6])} for r in rows]))";
    let out = std::process::Command::new("python3").arg("-c").arg(script).arg(&db).output().map_err(|e| format!("python3: {e}"))?;
    let _ = std::fs::remove_file(&db);
    let _ = std::fs::remove_file(tmp.join("cookies.sqlite-wal"));
    if !out.status.success() {
        return Err(format!("reading cookies failed: {}", String::from_utf8_lossy(&out.stderr)));
    }
    let rows: Vec<serde_json::Value> = serde_json::from_slice(&out.stdout).map_err(|e| e.to_string())?;

    let mut opts = LaunchOptionsBuilder::default();
    opts.headless(true).sandbox(false).user_data_dir(Some(PathBuf::from(PROFILE_DIR)));
    if let Ok(p) = std::env::var("STUDYBOT_CHROME") {
        opts.path(Some(PathBuf::from(p)));
    }
    let browser = Browser::new(opts.build().map_err(|e| e.to_string())?).map_err(|e| e.to_string())?;
    let tab = browser.new_tab().map_err(|e| e.to_string())?;
    let cookies: Vec<Network::CookieParam> = rows.iter().map(|r| {
        let domain = r["domain"].as_str().unwrap_or("").to_string();
        let path = r["path"].as_str().unwrap_or("/").to_string();
        let expires = r["expires"].as_f64().filter(|e| *e > 0.0);
        Network::CookieParam {
            name: r["name"].as_str().unwrap_or("").to_string(),
            value: r["value"].as_str().unwrap_or("").to_string(),
            url: Some(format!("https://{}{}", domain.trim_start_matches('.'), path)),
            domain: Some(domain),
            path: Some(path),
            secure: Some(r["secure"].as_bool().unwrap_or(false)),
            http_only: Some(r["http_only"].as_bool().unwrap_or(false)),
            same_site: None,
            expires,
            priority: None,
            same_party: None,
            source_scheme: None,
            source_port: None,
            partition_key: None,
        }
    }).collect();
    let n = cookies.len();
    tab.call_method(Network::SetCookies { cookies }).map_err(|e| e.to_string())?;
    println!("imported {n} cookies into {PROFILE_DIR}/");
    Ok(n)
}

pub fn login() -> Result<(), String> {
    let mut opts = LaunchOptionsBuilder::default();
    opts.headless(false)
        .sandbox(false)
        .window_size(Some((1280, 900)))
        .user_data_dir(Some(PathBuf::from(PROFILE_DIR)));
    if let Ok(p) = std::env::var("STUDYBOT_CHROME") {
        opts.path(Some(PathBuf::from(p)));
    }
    let browser = Browser::new(opts.build().map_err(|e| e.to_string())?)
        .map_err(|e| format!("could not open Chromium ({e}). Set STUDYBOT_CHROME to a Chrome or Chromium binary."))?;
    let tab = browser.new_tab().map_err(|e| e.to_string())?;
    tab.navigate_to(START_URL).map_err(|e| e.to_string())?;
    println!("Log in to UHasselt in the browser window (you type your own password there).");
    println!("When you are on your courses page, press Enter here to save the session.");
    let mut line = String::new();
    std::io::stdin().lock().read_line(&mut line).map_err(|e| e.to_string())?;
    println!("session saved in {PROFILE_DIR}/");
    Ok(())
}

/// If the browser is on the portal's sign-in page, waits (up to 20 minutes) for the student to log in there. Returns true when
/// it had to wait. The agent then carries on in the same window, so nothing has to be restarted.
pub fn wait_for_login(session: &crate::ff::Session) -> Result<bool, String> {
    let mut waited = false;
    for _ in 0..400 {
        let url = session.current_url().unwrap_or_default();
        let on_portal = url.contains("bb.uhasselt.be") && !crate::discover::is_login(&url) && !url.to_lowercase().contains("saml");
        if on_portal {
            if waited {
                println!("Logged in. StudyBot takes over now.");
            }
            return Ok(waited);
        }
        if !waited {
            waited = true;
            println!("\nPlease log in to the university portal in the browser window.\nStudyBot continues by itself as soon as you are in.");
            crate::notify::send("Please log in to the portal in the StudyBot browser window. StudyBot continues by itself once you are in.");
        }
        std::thread::sleep(std::time::Duration::from_secs(3));
    }
    Err("no login within 20 minutes".into())
}
