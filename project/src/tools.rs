//! Where the helper programs are (ffmpeg, yt-dlp, whisper, pdftotext). On Windows they are not on the PATH, so the copy in the
//! tools folder next to the program is used first. STUDYBOT_<NAME> (for example STUDYBOT_FFMPEG) points at any other copy.
use std::path::Path;

/// The program to run for `name`: the environment override, then tools/<name> (tools\<name>.exe on Windows), then the PATH.
pub fn path(name: &str) -> String {
    let var = format!("STUDYBOT_{}", name.to_uppercase().replace('-', "_"));
    if let Some(p) = std::env::var(&var).ok().filter(|p| !p.is_empty()) {
        return p;
    }
    let file = if cfg!(windows) { format!("{name}.exe") } else { name.to_string() };
    let local = Path::new("tools").join(&file);
    if local.exists() {
        return local.to_string_lossy().into_owned();
    }
    name.to_string()
}

/// The folder holding ffmpeg when it is in tools/, so yt-dlp can find it for audio conversion. None when ffmpeg is on the PATH.
pub fn ffmpeg_dir() -> Option<String> {
    let p = path("ffmpeg");
    Path::new(&p).parent().filter(|d| !d.as_os_str().is_empty()).map(|d| d.to_string_lossy().into_owned())
}

/// Puts the tools folder first on this program's PATH, so programs it starts (Whisper calls ffmpeg, yt-dlp converts audio,
/// pdftotext needs its DLLs) find the copies kept there.
pub fn add_to_path() {
    let Ok(dir) = std::env::current_dir().map(|d| d.join("tools")) else { return };
    if !dir.is_dir() {
        return;
    }
    let mut paths = vec![dir];
    paths.extend(std::env::split_paths(&std::env::var_os("PATH").unwrap_or_default()));
    if let Ok(joined) = std::env::join_paths(paths) {
        std::env::set_var("PATH", joined);
    }
}
