//! Signing in through a window of the user's own browser.
//!
//! On Windows, Chrome and the browsers made from it seal their cookies so
//! that no other program can read them, and that is left alone. Instead the
//! browser opens a window with an empty profile that belongs to YTNative. The
//! user signs in there, on Google's own page, and closes the window; the
//! session is read from that profile and the profile is deleted. No other
//! browser window uses the session afterwards, so YouTube renews it less
//! often behind the app's back.

use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::Duration;

use tokio::process::Command;
use ytnative_core::privacy;

/// Google's sign-in page, going on to YouTube.
const SIGN_IN_PAGE: &str = "https://accounts.google.com/ServiceLogin?service=youtube&continue=https%3A%2F%2Fwww.youtube.com%2Fsignin%3Faction_handle_signin%3Dtrue%26app%3Ddesktop%26next%3D%252F";
/// The profiles' folders in the cache folder.
const PREFIX: &str = "sign-in-";
/// How often a browser still letting go of its files is asked again.
const RETRIES: u32 = 10;
const RETRY_AFTER: Duration = Duration::from_millis(500);

/// Where Windows keeps `browser`'s program, by yt-dlp's name for it: an
/// environment variable naming a folder, and the path under it.
fn places(browser: &str) -> &'static [(&'static str, &'static str)] {
    match browser {
        "chrome" => &[
            ("ProgramFiles", "Google/Chrome/Application/chrome.exe"),
            ("ProgramFiles(x86)", "Google/Chrome/Application/chrome.exe"),
            ("LOCALAPPDATA", "Google/Chrome/Application/chrome.exe"),
        ],
        "edge" => &[
            ("ProgramFiles(x86)", "Microsoft/Edge/Application/msedge.exe"),
            ("ProgramFiles", "Microsoft/Edge/Application/msedge.exe"),
        ],
        "brave" => &[
            (
                "ProgramFiles",
                "BraveSoftware/Brave-Browser/Application/brave.exe",
            ),
            (
                "LOCALAPPDATA",
                "BraveSoftware/Brave-Browser/Application/brave.exe",
            ),
        ],
        "vivaldi" => &[
            ("LOCALAPPDATA", "Vivaldi/Application/vivaldi.exe"),
            ("ProgramFiles", "Vivaldi/Application/vivaldi.exe"),
        ],
        "chromium" => &[("LOCALAPPDATA", "Chromium/Application/chrome.exe")],
        _ => &[],
    }
}

/// The program of `browser` when it can open a sign-in window here.
pub(super) fn program_of(browser: &str) -> Option<PathBuf> {
    if !cfg!(windows) {
        return None;
    }
    places(browser)
        .iter()
        .filter_map(|(folder, path)| Some(PathBuf::from(std::env::var_os(folder)?).join(path)))
        .find(|program| program.is_file())
}

/// A browser profile for one sign-in. Dropping it deletes it.
struct Profile(PathBuf);

impl Profile {
    fn create(cache: &Path) -> std::io::Result<Self> {
        static OPENED: AtomicU32 = AtomicU32::new(0);
        let number = OPENED.fetch_add(1, Ordering::Relaxed);
        let folder = cache.join(format!("{PREFIX}{}-{number}", std::process::id()));
        std::fs::create_dir_all(&folder)?;
        Ok(Self(folder))
    }
}

impl Drop for Profile {
    fn drop(&mut self) {
        let folder = std::mem::take(&mut self.0);
        // The browser can take a moment to let go of its files.
        std::thread::spawn(move || {
            for _ in 0..RETRIES * 4 {
                match std::fs::remove_dir_all(&folder) {
                    Err(error) if error.kind() != std::io::ErrorKind::NotFound => {
                        std::thread::sleep(RETRY_AFTER);
                    }
                    _ => return,
                }
            }
            log::warn!("a sign-in window's data will be deleted at the next start");
        });
    }
}

/// Deletes what windows of an earlier run left, when the app closed first.
pub fn clear_sign_in_windows(cache: &Path) {
    let Ok(entries) = std::fs::read_dir(cache) else {
        return;
    };
    let own = format!("{PREFIX}{}-", std::process::id());
    for entry in entries.flatten() {
        let name = entry.file_name();
        let name = name.to_string_lossy();
        if name.starts_with(PREFIX)
            && !name.starts_with(&own)
            && std::fs::remove_dir_all(entry.path()).is_err()
        {
            log::warn!("could not delete an old sign-in window's data");
        }
    }
}

/// Opens a sign-in window of `browser` and gives the session as a `Cookie`
/// header once the user has closed it. Dropping the future closes the window.
///
/// `ytdlp` is the yt-dlp to run, and `cache` where the window's profile goes.
///
/// # Errors
///
/// One of the fixed messages in [`ytnative_core::privacy`].
pub async fn sign_in_window(ytdlp: &str, browser: &str, cache: &Path) -> Result<String, String> {
    let program = program_of(browser).ok_or(privacy::WINDOW_NOT_OPENED)?;
    let profile = Profile::create(cache).map_err(|_| privacy::WINDOW_NOT_OPENED)?;
    let mut child = Command::new(program)
        .args(arguments(&profile.0))
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .kill_on_drop(true)
        .spawn()
        .map_err(|_| privacy::WINDOW_NOT_OPENED)?;
    child.wait().await.map_err(|_| privacy::WINDOW_NOT_OPENED)?;
    let spec = format!("{browser}:{}", profile.0.join("Default").display());
    session_of(ytdlp, &spec).await.map_err(str::to_owned)
}

fn arguments(profile: &Path) -> Vec<std::ffi::OsString> {
    let mut folder = std::ffi::OsString::from("--user-data-dir=");
    folder.push(profile);
    [
        folder,
        "--no-first-run".into(),
        "--no-default-browser-check".into(),
        "--disable-sync".into(),
        // Closing its window has to end the browser, which is what tells the
        // app that the user is done.
        "--disable-background-mode".into(),
        "--new-window".into(),
        SIGN_IN_PAGE.into(),
    ]
    .into()
}

/// Reads the closed window's session.
async fn session_of(ytdlp: &str, spec: &str) -> Result<String, &'static str> {
    for _ in 0..RETRIES {
        match super::browser::read(ytdlp, spec).await {
            Ok((cookie, _)) => return Ok(cookie),
            Err(privacy::BROWSER_BUSY) => tokio::time::sleep(RETRY_AFTER).await,
            Err(privacy::BROWSER_SIGNED_OUT | privacy::BROWSER_NOT_FOUND) => {
                return Err(privacy::WINDOW_SIGNED_OUT);
            }
            Err(error) => return Err(error),
        }
    }
    Err(privacy::BROWSER_BUSY)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cache(name: &str) -> PathBuf {
        Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../.."))
            .join("target")
            .join(format!("sign-in-window-{name}-{}", std::process::id()))
    }

    #[test]
    fn the_window_has_its_own_profile_and_opens_googles_page() {
        let arguments = arguments(Path::new("synthetic folder"));
        assert_eq!(arguments[0], "--user-data-dir=synthetic folder");
        let page = arguments.last().unwrap().to_str().unwrap();
        assert!(page.starts_with("https://accounts.google.com/"));
        // Google refuses to sign in to a browser under a program's control.
        assert!(
            !arguments
                .iter()
                .any(|argument| argument.to_string_lossy().contains("remote-debugging"))
        );
    }

    #[test]
    fn a_window_leaves_nothing_behind() {
        let cache = cache("drop");
        let profile = Profile::create(&cache).unwrap();
        let folder = profile.0.clone();
        std::fs::write(folder.join("Cookies"), "synthetic").unwrap();
        drop(profile);
        for _ in 0..100 {
            if !folder.exists() {
                break;
            }
            std::thread::sleep(Duration::from_millis(20));
        }
        assert!(!folder.exists());
        std::fs::remove_dir_all(cache).unwrap();
    }

    #[test]
    fn the_next_start_clears_only_an_earlier_runs_windows() {
        let cache = cache("clear");
        for name in ["sign-in-1-0", "thumbnails"] {
            std::fs::create_dir_all(cache.join(name)).unwrap();
        }
        let open = Profile::create(&cache).unwrap();
        clear_sign_in_windows(&cache);
        assert!(!cache.join("sign-in-1-0").exists());
        assert!(cache.join("thumbnails").exists());
        assert!(open.0.exists(), "a window of this run stays");
        clear_sign_in_windows(&cache.join("missing"));
        let folder = open.0.clone();
        drop(open);
        for _ in 0..100 {
            if !folder.exists() {
                break;
            }
            std::thread::sleep(Duration::from_millis(20));
        }
        std::fs::remove_dir_all(cache).unwrap();
    }

    #[tokio::test]
    async fn an_unknown_browser_opens_no_window() {
        let cache = cache("unknown");
        assert_eq!(
            sign_in_window("yt-dlp", "firefox", &cache).await,
            Err(privacy::WINDOW_NOT_OPENED.to_owned())
        );
        assert!(!cache.exists());
    }
}
