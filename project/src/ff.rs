//! The browser StudyBot drives, through WebDriver (HTTP): Chrome with chromedriver, Edge with msedgedriver, Firefox with
//! geckodriver. The student picks one at start. Each browser has its own StudyBot profile folder, so the login done once in
//! that window is kept for later runs, and the student's own browser windows are never touched. Drivers are downloaded on
//! first use. Only the WebDriver calls below are made; no passwords are read or stored.
use serde_json::{json, Value};
use std::fs;
use std::io::{IsTerminal, Read, Write};
use std::net::TcpStream;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, OnceLock};
use std::time::Duration;

const PORT: u16 = 4444;
/// The browser the student chose last time, offered as the default next time.
const CHOICE_FILE: &str = "browser-profile/browser.txt";

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Kind {
    Chrome,
    Edge,
    Firefox,
}

impl Kind {
    pub fn name(self) -> &'static str {
        match self {
            Kind::Chrome => "chrome",
            Kind::Edge => "edge",
            Kind::Firefox => "firefox",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Kind::Chrome => "Google Chrome",
            Kind::Edge => "Microsoft Edge",
            Kind::Firefox => "Mozilla Firefox",
        }
    }

    fn driver(self) -> String {
        let base = match self {
            Kind::Chrome => "chromedriver",
            Kind::Edge => "msedgedriver",
            Kind::Firefox => "geckodriver",
        };
        if cfg!(windows) { format!("{base}.exe") } else { base.to_string() }
    }

    fn parse(s: &str) -> Option<Kind> {
        match s.trim().to_lowercase().as_str() {
            "1" | "chrome" => Some(Kind::Chrome),
            "2" | "edge" => Some(Kind::Edge),
            "3" | "firefox" => Some(Kind::Firefox),
            _ => None,
        }
    }
}

static CHOSEN: OnceLock<Kind> = OnceLock::new();

/// The browser for this run. It is asked for once, on first use: STUDYBOT_BROWSER skips the question, and so does a run
/// with no keyboard (the background service), which uses the last choice.
pub fn kind() -> Kind {
    *CHOSEN.get_or_init(choose)
}

fn choose() -> Kind {
    if let Some(k) = std::env::var("STUDYBOT_BROWSER").ok().and_then(|v| Kind::parse(&v)) {
        return k;
    }
    let default = fs::read_to_string(CHOICE_FILE).ok().and_then(|s| Kind::parse(&s)).unwrap_or(if cfg!(windows) { Kind::Edge } else { Kind::Firefox });
    if !std::io::stdin().is_terminal() {
        return default;
    }
    println!("Which browser should StudyBot use?");
    for (i, k) in [Kind::Chrome, Kind::Edge, Kind::Firefox].iter().enumerate() {
        let found = if binary(*k).is_some() { "" } else { "  (not found on this computer)" };
        let mark = if *k == default { "  [default]" } else { "" };
        println!("  {}) {}{found}{mark}", i + 1, k.label());
    }
    print!("Type 1, 2 or 3 and press Enter (Enter alone = {}): ", default.label());
    let _ = std::io::stdout().flush();
    let mut line = String::new();
    let _ = std::io::stdin().read_line(&mut line);
    let picked = Kind::parse(&line).unwrap_or(default);
    let _ = fs::create_dir_all("browser-profile");
    let _ = fs::write(CHOICE_FILE, picked.name());
    println!("Using {}.\n", picked.label());
    picked
}

fn env_path(vars: &[&str]) -> Option<String> {
    vars.iter().find_map(|v| std::env::var(v).ok()).filter(|p| !p.is_empty())
}

fn candidates(k: Kind) -> Vec<String> {
    if cfg!(windows) {
        let var = |n: &str| std::env::var(n).unwrap_or_default();
        let (pf, pf86, local) = (var("ProgramFiles"), var("ProgramFiles(x86)"), var("LOCALAPPDATA"));
        match k {
            Kind::Chrome => vec![
                format!(r"{pf}\Google\Chrome\Application\chrome.exe"),
                format!(r"{pf86}\Google\Chrome\Application\chrome.exe"),
                format!(r"{local}\Google\Chrome\Application\chrome.exe"),
            ],
            Kind::Edge => vec![format!(r"{pf86}\Microsoft\Edge\Application\msedge.exe"), format!(r"{pf}\Microsoft\Edge\Application\msedge.exe")],
            Kind::Firefox => vec![format!(r"{pf}\Mozilla Firefox\firefox.exe"), format!(r"{pf86}\Mozilla Firefox\firefox.exe")],
        }
    } else {
        let list: &[&str] = match k {
            Kind::Chrome => &["/usr/bin/google-chrome", "/usr/bin/chromium", "/usr/bin/chromium-browser"],
            Kind::Edge => &["/usr/bin/microsoft-edge"],
            Kind::Firefox => &["/snap/firefox/current/usr/lib/firefox/firefox", "/usr/bin/firefox"],
        };
        list.iter().map(|s| s.to_string()).collect()
    }
}

/// The browser program on this computer. STUDYBOT_CHROME_BINARY, STUDYBOT_EDGE_BINARY and STUDYBOT_FIREFOX_BINARY override it.
pub fn binary(k: Kind) -> Option<String> {
    let over = match k {
        Kind::Chrome => env_path(&["STUDYBOT_CHROME_BINARY", "STUDYBOT_CHROME"]),
        Kind::Edge => env_path(&["STUDYBOT_EDGE_BINARY"]),
        Kind::Firefox => env_path(&["STUDYBOT_FIREFOX_BINARY"]),
    };
    over.or_else(|| candidates(k).into_iter().find(|p| Path::new(p).exists()))
}

/// The StudyBot profile folder of the chosen browser. The login done in it is the one the bot uses.
pub fn profile_dir() -> String {
    if kind() == Kind::Firefox {
        if let Ok(p) = std::env::var("STUDYBOT_FF_PROFILE") {
            return p;
        }
        // The profile the bot has always used on this machine: it already holds the student's login.
        let legacy = format!("{}/snap/firefox/common/.mozilla/firefox/mP0j5d3T.Profile 1", std::env::var("HOME").unwrap_or_default());
        if cfg!(unix) && Path::new(&legacy).exists() {
            return legacy;
        }
    }
    let dir = std::env::current_dir().unwrap_or_default().join("browser-profile").join(kind().name());
    let _ = fs::create_dir_all(&dir);
    dir.to_string_lossy().into_owned()
}

pub struct Session {
    id: String,
}

impl Session {
    pub fn start(headless: bool) -> Result<Session, String> {
        Self::start_with(headless, None)
    }

    /// With a download folder, files the page offers for download are saved there without asking, and PDFs download
    /// instead of opening in the browser's viewer. The folder must be an absolute path.
    pub fn start_with(headless: bool, download_dir: Option<&str>) -> Result<Session, String> {
        let k = kind();
        let Some(bin) = binary(k) else {
            return Err(format!("{} was not found on this computer. Install it, choose another browser, or set STUDYBOT_{}_BINARY.", k.label(), k.name().to_uppercase()));
        };
        if k == Kind::Firefox {
            if let Some(pid) = firefox_using(&profile_dir()) {
                return Err(format!("Firefox (process {pid}) is already open on the StudyBot profile. Close that Firefox window, or run `studybot stop` if it is a leftover from the bot, then start again."));
            }
        }
        ensure_driver(k, &bin)?;
        let caps = capabilities(k, &bin, headless, download_dir);
        let v = call("POST", "/session", Some(caps))?;
        let id = v["value"]["sessionId"].as_str().ok_or("the browser driver gave no session")?.to_string();
        *SESSION.lock().unwrap_or_else(|e| e.into_inner()) = Some(id.clone());
        Ok(Session { id })
    }

    pub fn goto(&self, url: &str) -> Result<(), String> {
        call("POST", &format!("/session/{}/url", self.id), Some(json!({ "url": url })))?;
        Ok(())
    }

    /// Switches into an embedded frame by its position on the page, or back to the page itself with None.
    pub fn switch_frame(&self, index: Option<u32>) -> Result<(), String> {
        call("POST", &format!("/session/{}/frame", self.id), Some(json!({ "id": index })))?;
        Ok(())
    }

    pub fn back(&self) -> Result<(), String> {
        call("POST", &format!("/session/{}/back", self.id), Some(json!({})))?;
        Ok(())
    }

    pub fn current_url(&self) -> Result<String, String> {
        let v = call("GET", &format!("/session/{}/url", self.id), None)?;
        Ok(v["value"].as_str().unwrap_or("").to_string())
    }

    /// Runs a script in the page. The script must `return` its value.
    pub fn script(&self, js: &str) -> Result<Value, String> {
        self.script_args(js, vec![])
    }

    /// Same as `script`, with arguments available to the script as `arguments[0]`, `arguments[1]`, ...
    pub fn script_args(&self, js: &str, args: Vec<Value>) -> Result<Value, String> {
        let v = call("POST", &format!("/session/{}/execute/sync", self.id), Some(json!({ "script": js, "args": args })))?;
        Ok(v["value"].clone())
    }
}

/// The WebDriver "capabilities" for the chosen browser: its own profile, autoplay allowed (lecture players start with sound),
/// and PDFs and files saved to the download folder.
fn capabilities(k: Kind, bin: &str, headless: bool, download_dir: Option<&str>) -> Value {
    let profile = profile_dir();
    match k {
        Kind::Chrome | Kind::Edge => {
            let mut args = vec![
                format!("--user-data-dir={profile}"),
                "--no-first-run".to_string(),
                "--no-default-browser-check".to_string(),
                "--autoplay-policy=no-user-gesture-required".to_string(),
            ];
            if headless {
                args.push("--headless=new".to_string());
            }
            let mut prefs = json!({ "download.prompt_for_download": false, "plugins.always_open_pdf_externally": true });
            if let Some(dir) = download_dir {
                prefs["download.default_directory"] = json!(dir);
            }
            let options = json!({ "binary": bin, "args": args, "prefs": prefs, "excludeSwitches": ["enable-automation"] });
            let (name, key) = if k == Kind::Chrome { ("chrome", "goog:chromeOptions") } else { ("MicrosoftEdge", "ms:edgeOptions") };
            json!({ "capabilities": { "alwaysMatch": { "browserName": name, key: options } } })
        }
        Kind::Firefox => {
            let mut args = vec!["-profile".to_string(), profile, "--no-remote".to_string()];
            if headless {
                args.insert(0, "-headless".to_string());
            }
            let mut options = json!({ "binary": bin, "args": args });
            if let Some(dir) = download_dir {
                options["prefs"] = json!({
                    "browser.download.folderList": 2,
                    "browser.download.dir": dir,
                    "browser.download.useDownloadDir": true,
                    "browser.download.manager.showWhenStarting": false,
                    "browser.helperApps.neverAsk.saveToDisk": "application/pdf,application/octet-stream,application/zip,application/vnd.openxmlformats-officedocument.presentationml.presentation,application/vnd.openxmlformats-officedocument.wordprocessingml.document,application/msword,application/vnd.ms-powerpoint,text/plain,text/csv",
                    "pdfjs.disabled": true
                });
            }
            options["prefs"]["media.autoplay.default"] = json!(0);
            options["prefs"]["media.autoplay.blocking_policy"] = json!(0);
            json!({ "capabilities": { "alwaysMatch": { "browserName": "firefox", "moz:firefoxOptions": options } } })
        }
    }
}

/// True while the browser should stay open for the student: set for every stop except a finished goal.
static KEEP_OPEN: AtomicBool = AtomicBool::new(true);
static DRIVER: Mutex<Option<Child>> = Mutex::new(None);
static SESSION: Mutex<Option<String>> = Mutex::new(None);

/// Leave the browser open (true) or close it when the session ends (false). The agent leaves it open unless the goal is done.
pub fn keep_open(keep: bool) {
    KEEP_OPEN.store(keep, Ordering::SeqCst);
}

pub fn left_open() -> bool {
    KEEP_OPEN.load(Ordering::SeqCst)
}

/// Closes the automation browser and its driver: the open session first, then the driver this run started, then anything an
/// earlier run left behind. Used at a normal rest between background sessions, before a retry, and by `studybot stop`.
pub fn close_automation() {
    if let Some(id) = SESSION.lock().unwrap_or_else(|e| e.into_inner()).take() {
        let _ = call("DELETE", &format!("/session/{id}"), None);
    }
    if let Some(mut child) = DRIVER.lock().unwrap_or_else(|e| e.into_inner()).take() {
        let _ = child.kill();
        let _ = child.wait();
    }
    kill_leftovers();
}

/// Stops drivers and StudyBot-profile browsers left by an earlier run. Only automation is matched: the student's own browser
/// windows use another profile folder and are never touched.
fn kill_leftovers() {
    let quiet = |mut c: Command| {
        let _ = c.stdout(Stdio::null()).stderr(Stdio::null()).status();
    };
    if cfg!(windows) {
        for d in ["chromedriver.exe", "msedgedriver.exe", "geckodriver.exe"] {
            let mut c = Command::new("taskkill");
            c.args(["/F", "/T", "/IM", d]);
            quiet(c);
        }
        let ps = "Get-CimInstance Win32_Process | Where-Object { $_.CommandLine -like '*browser-profile*' -and $_.Name -match 'chrome|msedge|firefox' } | ForEach-Object { Stop-Process -Id $_.ProcessId -Force }";
        let mut c = Command::new("powershell");
        c.args(["-NoProfile", "-Command", ps]);
        quiet(c);
    } else {
        for pattern in ["geckodriver --port", "chromedriver --port", "msedgedriver --port", "firefox.*--marionette", "browser-profile/(chrome|edge|firefox)"] {
            let mut c = Command::new("pkill");
            c.args(["-f", pattern]);
            quiet(c);
        }
    }
}

/// The process id of a running Firefox that holds this profile folder, read from the profile's lock (a link named
/// "<address>:+<pid>"). None when the profile is free, or the lock is left over from a Firefox that is gone.
fn firefox_using(profile: &str) -> Option<u32> {
    let target = fs::read_link(Path::new(profile).join("lock")).ok()?;
    let pid: u32 = target.to_string_lossy().rsplit('+').next()?.parse().ok()?;
    Path::new(&format!("/proc/{pid}")).exists().then_some(pid)
}

fn port_open() -> bool {
    TcpStream::connect_timeout(&([127, 0, 0, 1], PORT).into(), Duration::from_millis(300)).is_ok()
}

impl Drop for Session {
    /// A finished goal closes the browser cleanly, so the profile is saved and unlocked. Any other stop leaves the window open
    /// for the student to take over.
    fn drop(&mut self) {
        if KEEP_OPEN.load(Ordering::SeqCst) {
            return;
        }
        let _ = call("DELETE", &format!("/session/{}", self.id), None);
    }
}

/// Starts the driver for the chosen browser. Another one still running holds the profile, which makes every new session fail,
/// so that is reported instead of starting a second browser.
fn ensure_driver(k: Kind, bin: &str) -> Result<(), String> {
    if port_open() {
        return Err("The automated browser is still open from an earlier run. Close that browser window, or run `studybot stop`, then start again.".into());
    }
    let driver = driver_path(k, bin)?;
    let mut cmd = Command::new(&driver);
    cmd.arg(format!("--port={PORT}")).stdout(Stdio::null()).stderr(Stdio::null());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x0800_0000); // no extra console window
    }
    let child = cmd.spawn().map_err(|e| format!("could not start {}: {e}", driver.display()))?;
    *DRIVER.lock().unwrap_or_else(|e| e.into_inner()) = Some(child);
    for _ in 0..75 {
        if port_open() {
            return Ok(());
        }
        std::thread::sleep(Duration::from_millis(200));
    }
    Err(format!("{} did not start", k.driver()))
}

// ---- drivers: found, or downloaded on first use ----

/// The driver program: STUDYBOT_<BROWSER>DRIVER, a system install, or the copy kept in drivers/<browser>/. A downloaded
/// chromedriver or msedgedriver is only good for its browser's major version, so it is fetched again after a browser update.
fn driver_path(k: Kind, bin: &str) -> Result<PathBuf, String> {
    if let Some(p) = env_path(&[&format!("STUDYBOT_{}DRIVER", k.name().to_uppercase())]) {
        return Ok(p.into());
    }
    if cfg!(unix) && k == Kind::Firefox {
        if let Some(p) = ["/snap/bin/geckodriver", "/usr/local/bin/geckodriver", "/usr/bin/geckodriver"].iter().find(|p| Path::new(p).exists()) {
            return Ok(p.into());
        }
    }
    let dir = PathBuf::from("drivers").join(k.name());
    let exe = dir.join(k.driver());
    let major = major_version(bin);
    let want = if k == Kind::Firefox { String::new() } else { major.map(|m| m.to_string()).unwrap_or_default() };
    let stamp = dir.join("major.txt");
    if exe.exists() && fs::read_to_string(&stamp).map(|s| s.trim() == want).unwrap_or(false) {
        return Ok(exe);
    }
    if k != Kind::Firefox && major.is_none() {
        return Err(format!("could not read the version of {}. Set STUDYBOT_{}DRIVER to its driver program.", k.label(), k.name().to_uppercase()));
    }
    println!("Downloading the {} driver (first run only)...", k.label());
    fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let url = driver_url(k, major)?;
    unzip_driver(&get(&url)?, &k.driver(), &exe)?;
    let _ = fs::write(&stamp, &want);
    Ok(exe)
}

fn get(url: &str) -> Result<Vec<u8>, String> {
    let mut buf = Vec::new();
    ureq::get(url)
        .set("User-Agent", "studybot")
        .call()
        .map_err(|e| format!("{url}: {e}"))?
        .into_reader()
        .read_to_end(&mut buf)
        .map_err(|e| format!("{url}: {e}"))?;
    Ok(buf)
}

/// Where the driver for this browser version is published.
fn driver_url(k: Kind, major: Option<u32>) -> Result<String, String> {
    let platform = if cfg!(windows) { "win64" } else { "linux64" };
    match k {
        Kind::Chrome => {
            let m = major.ok_or("unknown Chrome version")?;
            let list: Value = serde_json::from_slice(&get("https://googlechromelabs.github.io/chrome-for-testing/latest-versions-per-milestone-with-downloads.json")?).map_err(|e| e.to_string())?;
            list["milestones"][m.to_string()]["downloads"]["chromedriver"]
                .as_array()
                .and_then(|a| a.iter().find(|d| d["platform"] == platform))
                .and_then(|d| d["url"].as_str().map(String::from))
                .ok_or_else(|| format!("no chromedriver is published for Chrome {m}. Update Chrome, or set STUDYBOT_CHROMEDRIVER."))
        }
        Kind::Edge => {
            let m = major.ok_or("unknown Edge version")?;
            let which = if cfg!(windows) { "WINDOWS" } else { "LINUX" };
            let version = decode_text(&get(&format!("https://msedgedriver.microsoft.com/LATEST_RELEASE_{m}_{which}"))?);
            Ok(format!("https://msedgedriver.microsoft.com/{version}/edgedriver_{platform}.zip"))
        }
        Kind::Firefox => {
            if !cfg!(windows) {
                return Err("geckodriver was not found. Install it, or set STUDYBOT_FIREFOXDRIVER.".into());
            }
            let release: Value = serde_json::from_slice(&get("https://api.github.com/repos/mozilla/geckodriver/releases/latest")?).map_err(|e| e.to_string())?;
            let tag = release["tag_name"].as_str().ok_or("could not find the latest geckodriver")?;
            Ok(format!("https://github.com/mozilla/geckodriver/releases/download/{tag}/geckodriver-{tag}-win64.zip"))
        }
    }
}

/// Microsoft publishes its version files as UTF-16 text.
fn decode_text(b: &[u8]) -> String {
    if b.starts_with(&[0xFF, 0xFE]) {
        let units: Vec<u16> = b[2..].chunks(2).filter(|c| c.len() == 2).map(|c| u16::from_le_bytes([c[0], c[1]])).collect();
        String::from_utf16_lossy(&units).trim().to_string()
    } else {
        String::from_utf8_lossy(b).trim().to_string()
    }
}

/// The browser's major version, such as 126, read from the program itself.
fn major_version(bin: &str) -> Option<u32> {
    let out = if cfg!(windows) {
        Command::new("powershell").args(["-NoProfile", "-Command", &format!("(Get-Item -LiteralPath '{bin}').VersionInfo.ProductVersion")]).output().ok()?
    } else {
        Command::new(bin).arg("--version").output().ok()?
    };
    String::from_utf8_lossy(&out.stdout).split(|c: char| !c.is_ascii_digit()).find(|s| s.len() >= 2)?.parse().ok()
}

/// Saves the driver program from a downloaded zip.
fn unzip_driver(bytes: &[u8], exe: &str, dest: &Path) -> Result<(), String> {
    let mut zip = zip::ZipArchive::new(std::io::Cursor::new(bytes)).map_err(|e| format!("driver download: {e}"))?;
    for i in 0..zip.len() {
        let mut f = zip.by_index(i).map_err(|e| e.to_string())?;
        if !f.is_dir() && f.name().rsplit('/').next() == Some(exe) {
            let mut out = fs::File::create(dest).map_err(|e| format!("{}: {e}", dest.display()))?;
            std::io::copy(&mut f, &mut out).map_err(|e| e.to_string())?;
            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                let _ = fs::set_permissions(dest, fs::Permissions::from_mode(0o755));
            }
            return Ok(());
        }
    }
    Err(format!("{exe} was not in the downloaded driver"))
}

fn call(method: &str, path: &str, body: Option<Value>) -> Result<Value, String> {
    let url = format!("http://127.0.0.1:{PORT}{path}");
    let agent = ureq::AgentBuilder::new().timeout(Duration::from_secs(120)).build();
    let req = match method {
        "GET" => agent.get(&url),
        "DELETE" => agent.delete(&url),
        _ => agent.post(&url),
    };
    let res = match body {
        Some(b) => req.send_json(b),
        None => req.call(),
    };
    match res {
        Ok(r) => r.into_json::<Value>().or_else(|_| Ok(Value::Null)),
        Err(ureq::Error::Status(code, r)) => Err(format!(
            "webdriver {code}: {}",
            r.into_string().unwrap_or_default().chars().take(200).collect::<String>()
        )),
        Err(e) => Err(e.to_string()),
    }
}
