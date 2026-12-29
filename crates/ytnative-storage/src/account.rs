//! The signed-in YouTube account: its session cookies, where they come
//! from, and where they are kept.
//!
//! YouTube has no sign-in for third-party clients that reaches history,
//! the home feed or Watch later (its Data API dropped them), so the session
//! is the one a browser holds: the `.youtube.com` cookies, from a
//! cookies.txt file or read from the browser through yt-dlp. Those cookies
//! are the account's session, so they only ever live in the platform
//! credential store, never in a file and never in the log. The InnerTube
//! client (`ytnative_youtube::innertube`) keeps them in memory only.

use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use keyring_core::api::CredentialStore;
use ytnative_core::privacy;

mod browser;
mod window;

pub use window::{clear_sign_in_windows, sign_in_window};

const SERVICE: &str = "ytnative";
/// One entry per account: `youtube-session-<id>`. `youtube-session` was
/// the single account's key before there were names.
const COOKIE_KEY: &str = "youtube-session";
/// How long a credential store may take before it counts as unavailable.
const STORE_TIMEOUT: Duration = Duration::from_secs(20);

/// The `Cookie` header value for YouTube from a Netscape cookies.txt:
/// `.youtube.com` cookies for every path under `/`, as yt-dlp reads them.
/// Lines for other sites are skipped.
pub fn cookie_header(cookies_txt: &str) -> Result<String, String> {
    let mut pairs = Vec::new();
    for line in cookies_txt.lines() {
        let line = line.trim();
        let line = match line.strip_prefix("#HttpOnly_") {
            Some(line) => line,
            None if line.is_empty() || line.starts_with('#') => continue,
            None => line,
        };
        let fields: Vec<&str> = line.split('\t').collect();
        if fields.len() != 7 {
            return Err(privacy::NOT_COOKIES_TXT.to_owned());
        }
        let [domain, subdomains, path, _secure, _expires, name, value] = [
            fields[0], fields[1], fields[2], fields[3], fields[4], fields[5], fields[6],
        ];
        if domain == ".youtube.com" && subdomains.eq_ignore_ascii_case("TRUE") && path == "/" {
            pairs.push(format!("{name}={value}"));
        }
    }
    let header = pairs.join("; ");
    if !is_signed_in(&header) {
        return Err(privacy::COOKIES_SIGNED_OUT.to_owned());
    }
    Ok(header)
}

/// Whether a cookie header carries a finished YouTube sign-in: YouTube signs
/// requests with SAPISID (or its __Secure- twin), and videos play with it.
fn is_signed_in(header: &str) -> bool {
    header
        .split("; ")
        .any(|pair| pair.starts_with("SAPISID=") || pair.starts_with("__Secure-3PAPISID="))
        && plays_videos(header)
}

/// Whether yt-dlp looks videos up as the account of a cookie header. Google
/// gives the account's cookies first and YouTube adds `LOGIN_INFO` at the end
/// of signing in; without it yt-dlp goes on signed out and says nothing.
pub fn plays_videos(header: &str) -> bool {
    header
        .split("; ")
        .any(|pair| pair.starts_with("LOGIN_INFO="))
}

/// `browser` is yt-dlp's name, optionally `browser:profile`.
pub fn split_browser(spec: &str) -> (String, Option<String>) {
    match spec.split_once(':') {
        Some((browser, profile)) => (browser.to_owned(), Some(profile.to_owned())),
        None => (spec.to_owned(), None),
    }
}

/// The YouTube session of a browser profile, read by the yt-dlp at `ytdlp`.
pub async fn cookies_from_browser(ytdlp: &str, spec: &str) -> Result<String, String> {
    browser::read(ytdlp, spec)
        .await
        .map(|(cookie, _)| cookie)
        .map_err(str::to_owned)
}

/// yt-dlp's `--cookies-from-browser` value for this browser, naming the
/// keyring that opened it: the yt-dlp mpv runs would guess as wrongly as
/// it does here. Nothing secret is in it.
pub async fn ytdl_browser(ytdlp: &str, spec: &str) -> Result<String, String> {
    let (_, keyring) = browser::read(ytdlp, spec).await?;
    let (browser, profile) = split_browser(spec);
    Ok(ytdl_browser_spec(&browser, keyring, profile.as_deref()))
}

/// `browser[+keyring][:profile]`, as yt-dlp takes it.
fn ytdl_browser_spec(browser: &str, keyring: &str, profile: Option<&str>) -> String {
    let mut spec = browser.to_owned();
    if !keyring.is_empty() {
        spec.push('+');
        spec.push_str(keyring);
    }
    if let Some(profile) = profile {
        spec.push(':');
        spec.push_str(profile);
    }
    spec
}

/// The browsers whose data is on this computer, by yt-dlp's names.
pub fn installed_browsers() -> Vec<&'static str> {
    let Some(dirs) = BrowserDirs::current() else {
        return Vec::new();
    };
    installed_browsers_in(&dirs)
}

fn installed_browsers_in(dirs: &BrowserDirs) -> Vec<&'static str> {
    ytnative_core::model::BROWSERS
        .into_iter()
        .filter(|browser| dirs.roots(browser).iter().any(|root| root.exists()))
        .collect()
}

#[derive(Clone, Copy)]
enum BrowserPlatform {
    Linux,
    Macos,
    Windows,
}

struct BrowserDirs {
    platform: BrowserPlatform,
    home: PathBuf,
    config: PathBuf,
    roaming: PathBuf,
}

impl BrowserDirs {
    fn current() -> Option<Self> {
        let platform = if cfg!(windows) {
            BrowserPlatform::Windows
        } else if cfg!(target_os = "macos") {
            BrowserPlatform::Macos
        } else {
            BrowserPlatform::Linux
        };
        let home = std::env::var_os(if cfg!(windows) { "USERPROFILE" } else { "HOME" })
            .map(PathBuf::from)?;
        let config = match platform {
            BrowserPlatform::Windows => std::env::var_os("LOCALAPPDATA")
                .map(PathBuf::from)
                .unwrap_or_else(|| home.join("AppData/Local")),
            BrowserPlatform::Macos => home.join("Library/Application Support"),
            BrowserPlatform::Linux => std::env::var_os("XDG_CONFIG_HOME")
                .map(PathBuf::from)
                .unwrap_or_else(|| home.join(".config")),
        };
        let roaming = std::env::var_os("APPDATA")
            .map(PathBuf::from)
            .unwrap_or_else(|| home.join("AppData/Roaming"));
        Some(Self {
            platform,
            home,
            config,
            roaming,
        })
    }

    fn roots(&self, browser: &str) -> Vec<PathBuf> {
        let config = &self.config;
        let path = match (self.platform, browser) {
            (BrowserPlatform::Linux, "firefox") => {
                return vec![
                    self.home.join(".mozilla/firefox"),
                    config.join("mozilla/firefox"),
                ];
            }
            (BrowserPlatform::Linux, "chromium") => "chromium",
            (BrowserPlatform::Linux, "chrome") => "google-chrome",
            (BrowserPlatform::Linux, "brave") => "BraveSoftware/Brave-Browser",
            (BrowserPlatform::Linux, "vivaldi") => "vivaldi",
            (BrowserPlatform::Linux, "edge") => "microsoft-edge",
            (BrowserPlatform::Linux, "opera") => "opera",
            (BrowserPlatform::Macos, "firefox") => "Firefox",
            (BrowserPlatform::Macos, "chromium") => "Chromium",
            (BrowserPlatform::Macos, "chrome") => "Google/Chrome",
            (BrowserPlatform::Macos, "brave") => "BraveSoftware/Brave-Browser",
            (BrowserPlatform::Macos, "vivaldi") => "Vivaldi",
            (BrowserPlatform::Macos, "edge") => "Microsoft Edge",
            (BrowserPlatform::Macos, "opera") => "com.operasoftware.Opera",
            (BrowserPlatform::Windows, "firefox") => {
                return vec![self.roaming.join("Mozilla/Firefox")];
            }
            (BrowserPlatform::Windows, "opera") => {
                return vec![self.roaming.join("Opera Software/Opera Stable")];
            }
            (BrowserPlatform::Windows, "chromium") => "Chromium/User Data",
            (BrowserPlatform::Windows, "chrome") => "Google/Chrome/User Data",
            (BrowserPlatform::Windows, "brave") => "BraveSoftware/Brave-Browser/User Data",
            (BrowserPlatform::Windows, "vivaldi") => "Vivaldi/User Data",
            (BrowserPlatform::Windows, "edge") => "Microsoft/Edge/User Data",
            _ => return Vec::new(),
        };
        vec![config.join(path)]
    }
}

/// A browser profile the sign-in form offers: one click signs in with its
/// YouTube login, so nobody has to know the profile's folder name.
#[derive(Clone, Debug, PartialEq)]
pub struct BrowserProfile {
    /// yt-dlp's name for the browser.
    pub browser: &'static str,
    /// The profile as yt-dlp takes it after `browser:` (a folder under the
    /// browser's own, or a whole path); `None` is the browser's default.
    pub profile: Option<String>,
    /// The name the browser shows for it ("Personal", "Person 1").
    pub name: String,
    /// The Google account the browser itself is signed in to, if any: a
    /// hint for picking, shown only in the form.
    pub email: Option<String>,
    /// The browser keeps its cookies from other programs, so signing in
    /// opens a separate window of it ([`sign_in_window`]) instead of reading
    /// a profile.
    pub window: bool,
}

impl BrowserProfile {
    /// `browser[:profile]`, as an account's source keeps it.
    pub fn spec(&self) -> String {
        match &self.profile {
            Some(profile) => format!("{}:{profile}", self.browser),
            None => self.browser.to_owned(),
        }
    }

    /// The account name to suggest: the e-mail's user, else the profile's
    /// own name unless it is a browser's placeholder.
    pub fn suggested_name(&self) -> String {
        if let Some(email) = &self.email
            && let Some(user) = email.split('@').next()
            && !user.is_empty()
        {
            return user.to_owned();
        }
        let placeholder = self.name.is_empty()
            || self.name == "Default"
            || self.name.starts_with("Person ")
            || self.name.starts_with("Profile ")
            || self.name.starts_with("default");
        if placeholder {
            ytnative_core::model::browser_label(self.browser)
        } else {
            self.name.clone()
        }
    }
}

/// Returns the installed browser identifiers together with all discovered
/// profiles in a single pass over OS profile directories.
pub fn discover_browsers() -> (Vec<&'static str>, Vec<BrowserProfile>) {
    let Some(dirs) = BrowserDirs::current() else {
        return (Vec::new(), Vec::new());
    };
    let browsers = installed_browsers_in(&dirs);
    let profiles = browser_profiles_for(&dirs, &browsers, opens_window);
    (browsers, profiles)
}

/// Whether `browser` can open a sign-in window on this computer.
fn opens_window(browser: &str) -> bool {
    window::program_of(browser).is_some()
}

/// Every profile of every browser on this computer, as far as the
/// browsers' own profile lists tell (Chromium's `Local State`, Firefox's
/// `profiles.ini`). Only names are read, never cookies.
pub fn browser_profiles() -> Vec<BrowserProfile> {
    let Some(dirs) = BrowserDirs::current() else {
        return Vec::new();
    };
    browser_profiles_in(&dirs)
}

fn browser_profiles_in(dirs: &BrowserDirs) -> Vec<BrowserProfile> {
    let browsers = installed_browsers_in(dirs);
    browser_profiles_for(dirs, &browsers, opens_window)
}

fn browser_profiles_for(
    dirs: &BrowserDirs,
    browsers: &[&'static str],
    opens_window: impl Fn(&str) -> bool,
) -> Vec<BrowserProfile> {
    let mut profiles = Vec::new();
    for &browser in browsers {
        if browser == "firefox" {
            for root in dirs.roots(browser) {
                let Ok(ini) = std::fs::read_to_string(root.join("profiles.ini")) else {
                    continue;
                };
                for (path, name, relative) in firefox_profiles(&ini) {
                    let profile = if relative {
                        root.join(&path).display().to_string()
                    } else {
                        path
                    };
                    profiles.push(BrowserProfile {
                        browser,
                        profile: Some(profile),
                        name,
                        email: None,
                        window: false,
                    });
                }
            }
            continue;
        }
        let Some(dir) = dirs.roots(browser).into_iter().find(|dir| dir.exists()) else {
            continue;
        };
        let state = std::fs::read_to_string(dir.join("Local State"))
            .map(|json| chromium_state(&json))
            .unwrap_or_default();
        let window = state.sealed && opens_window(browser);
        let found = if window { Vec::new() } else { state.profiles };
        if found.is_empty() {
            profiles.push(BrowserProfile {
                browser,
                profile: None,
                name: String::new(),
                email: None,
                window,
            });
        }
        for (folder, name, email) in found {
            profiles.push(BrowserProfile {
                browser,
                // "Default" is what yt-dlp reads with no profile at all.
                profile: (folder != "Default").then_some(folder),
                name,
                email,
                window: false,
            });
        }
    }
    profiles
}

#[derive(serde::Deserialize)]
struct LocalState {
    profile: Option<LocalStateProfile>,
    os_crypt: Option<LocalStateCrypt>,
}

#[derive(serde::Deserialize)]
struct LocalStateProfile {
    /// Each profile's entry is read on its own (see `chromium_state`):
    /// one a browser wrote oddly must not hide the others.
    #[serde(default)]
    info_cache: BTreeMap<String, serde_json::Value>,
}

#[derive(serde::Deserialize)]
struct LocalStateCrypt {
    /// Present when the cookies are sealed to the browser itself. The key is
    /// skipped, never kept.
    app_bound_encrypted_key: Option<serde::de::IgnoredAny>,
}

/// What a Chromium `Local State` tells.
#[derive(Debug, Default, PartialEq)]
struct ChromiumState {
    /// `(folder, name, e-mail)` of each profile, "Default" first, then by
    /// folder.
    profiles: Vec<(String, String, Option<String>)>,
    /// Other programs cannot read this browser's cookies.
    sealed: bool,
}

fn chromium_state(local_state: &str) -> ChromiumState {
    let Ok(parsed) = serde_json::from_str::<LocalState>(local_state) else {
        return ChromiumState::default();
    };
    let sealed = parsed
        .os_crypt
        .is_some_and(|crypt| crypt.app_bound_encrypted_key.is_some());
    let cache = parsed
        .profile
        .map(|profile| profile.info_cache)
        .unwrap_or_default();
    let mut profiles: Vec<(String, String, Option<String>)> = Vec::with_capacity(cache.len());
    for (folder, info) in cache {
        // A field that is missing or not a string is skipped, not fatal.
        let text = |key: &str| info.get(key).and_then(serde_json::Value::as_str);
        let name = text("name")
            .or_else(|| text("gaia_name"))
            .unwrap_or(&folder)
            .to_owned();
        let email = text("user_name")
            .filter(|email| email.contains('@'))
            .map(str::to_owned);
        let row = (folder, name, email);
        if row.0 == "Default" {
            profiles.insert(0, row);
        } else {
            profiles.push(row);
        }
    }
    ChromiumState { profiles, sealed }
}

/// `(path, name, relative)` of each profile in a Firefox `profiles.ini`,
/// the default one first.
fn firefox_profiles(ini: &str) -> Vec<(String, String, bool)> {
    let mut profiles = Vec::new();
    let mut defaults = Vec::new();
    let mut section = String::new();
    let (mut path, mut name, mut relative) = (None, None, true);
    let mut flush = |section: &str,
                     path: &mut Option<String>,
                     name: &mut Option<String>,
                     relative: &mut bool| {
        if section.starts_with("Profile")
            && let Some(found) = path.take()
        {
            let label = name.take().unwrap_or_else(|| found.clone());
            profiles.push((found, label, *relative));
        }
        *name = None;
        *relative = true;
    };
    for line in ini.lines().map(str::trim) {
        if let Some(header) = line
            .strip_prefix('[')
            .and_then(|line| line.strip_suffix(']'))
        {
            flush(&section, &mut path, &mut name, &mut relative);
            section = header.to_owned();
            continue;
        }
        let Some((key, value)) = line.split_once('=') else {
            continue;
        };
        match key {
            "Path" => path = Some(value.to_owned()),
            "Name" => name = Some(value.to_owned()),
            "IsRelative" => relative = value != "0",
            // The [Install…] sections name the profile each install uses.
            "Default" if section.starts_with("Install") => defaults.push(value.to_owned()),
            _ => {}
        }
    }
    flush(&section, &mut path, &mut name, &mut relative);
    profiles.sort_by_key(|(path, _, _)| !defaults.contains(path));
    profiles
}

fn credential_store() -> Result<Arc<CredentialStore>, keyring_core::Error> {
    #[cfg(target_os = "linux")]
    let store = zbus_secret_service_keyring_store::Store::new()?;
    #[cfg(target_os = "macos")]
    let store = apple_native_keyring_store::keychain::Store::new()?;
    #[cfg(windows)]
    let store = windows_native_keyring_store::Store::new()?;
    Ok(store)
}

/// What a credential store failure means to the user. The store's own
/// error text can carry platform data, so it is never shown or logged.
fn store_error(error: keyring_core::Error) -> String {
    match error {
        keyring_core::Error::NoStorageAccess(_) => {
            "The system keyring is locked. Unlock it to stay signed in.".to_owned()
        }
        _ => "The system keyring is unavailable, so the session cannot be kept.".to_owned(),
    }
}

/// The account's keyring key.
fn session_key(id: u32) -> String {
    format!("{COOKIE_KEY}-{id}")
}

/// One credential-store call at a time: the timeout abandons the *wait*,
/// never the call, so a store that hangs serializes its failures instead
/// of stacking abandoned threads.
static STORE_CALLS: std::sync::LazyLock<std::sync::Arc<tokio::sync::Semaphore>> =
    std::sync::LazyLock::new(|| std::sync::Arc::new(tokio::sync::Semaphore::new(1)));

/// Runs a blocking credential-store call off the runtime's workers, and
/// gives up on a store that does not answer (a keyring waiting on a
/// password prompt nobody sees).
async fn with_store<T: Send + 'static>(
    call: impl FnOnce() -> Result<T, String> + Send + 'static,
) -> Result<T, String> {
    with_store_timeout(STORE_CALLS.clone(), STORE_TIMEOUT, call).await
}

async fn with_store_timeout<T: Send + 'static>(
    store: std::sync::Arc<tokio::sync::Semaphore>,
    timeout: std::time::Duration,
    call: impl FnOnce() -> Result<T, String> + Send + 'static,
) -> Result<T, String> {
    let Ok(Ok(turn)) = tokio::time::timeout(timeout, store.acquire_owned()).await else {
        return Err("The system keyring did not respond.".to_owned());
    };
    match tokio::time::timeout(
        timeout,
        tokio::task::spawn_blocking(move || {
            let _turn = turn;
            call()
        }),
    )
    .await
    {
        Ok(Ok(result)) => result,
        Ok(Err(_)) => Err("The system keyring failed.".to_owned()),
        Err(_) => Err("The system keyring did not respond.".to_owned()),
    }
}

/// A timed-out or canceled write is rolled back before the store permit is
/// released. A later operation can therefore never be erased by that rollback.
async fn with_store_write<T: Send + 'static>(
    store: Arc<tokio::sync::Semaphore>,
    timeout: Duration,
    write: impl FnOnce() -> Result<T, String> + Send + 'static,
    rollback: impl FnOnce(T) -> Result<(), String> + Send + 'static,
) -> Result<(), String> {
    let Ok(Ok(turn)) = tokio::time::timeout(timeout, store.acquire_owned()).await else {
        return Err("The system keyring did not respond.".to_owned());
    };
    let (result_send, result_recv) = tokio::sync::oneshot::channel();
    let (commit_send, commit_recv) = std::sync::mpsc::channel();
    tokio::task::spawn_blocking(move || {
        let _turn = turn;
        match write() {
            Ok(previous) => {
                // Commit only when the waiting caller actually receives the
                // result. Dropping that caller also abandons the write.
                if (result_send.send(Ok(())).is_err() || commit_recv.recv().is_err())
                    && rollback(previous).is_err()
                {
                    log::warn!("could not restore a timed-out keyring write");
                }
            }
            Err(error) => {
                let _ = result_send.send(Err(error));
            }
        }
    });
    match tokio::time::timeout(timeout, result_recv).await {
        Ok(Ok(Ok(()))) => commit_send
            .send(())
            .map_err(|_| "The system keyring failed.".to_owned()),
        Ok(Ok(Err(error))) => Err(error),
        Ok(Err(_)) => Err("The system keyring failed.".to_owned()),
        Err(_) => Err("The system keyring did not respond.".to_owned()),
    }
}

pub async fn save_session(id: u32, cookie: String) -> Result<(), String> {
    let key = session_key(id);
    let kept = key.clone();
    with_store_write(
        STORE_CALLS.clone(),
        STORE_TIMEOUT,
        move || {
            let store = credential_store().map_err(store_error)?;
            write_session(store.as_ref(), &key, &cookie, ENTRY_LIMIT)
        },
        move |previous| {
            let store = credential_store().map_err(store_error)?;
            restore_entries(store.as_ref(), &kept, previous)
        },
    )
    .await
}

/// The largest secret the store keeps in one entry. Windows' Credential
/// Manager takes 2560 bytes, less than many YouTube sessions.
const ENTRY_LIMIT: usize = if cfg!(windows) { 2560 } else { usize::MAX };
/// How many entries one session may take: 40 KB on Windows, well above what
/// a browser sends one site.
const MAX_ENTRIES: usize = 16;
/// Starts the first entry of a session kept in several, followed by how many
/// there are and the whole session's [`checksum`]. No cookie looks like it.
const SPLIT_MARK: &str = "ytnative-split ";
/// Room for the mark's line.
const SPLIT_LINE: usize = 64;

const DAMAGED: &str = "The stored session is damaged.";

/// The key of a session's entry `number`; the first has the session's own.
fn entry_key(key: &str, number: usize) -> String {
    if number == 0 {
        key.to_owned()
    } else {
        format!("{key}.{number}")
    }
}

/// Tells whether every entry belongs to the same session (FNV-1a): one can
/// be left from an earlier session if the computer stops between two writes.
fn checksum(text: &str) -> u64 {
    text.bytes().fold(0xcbf2_9ce4_8422_2325, |hash, byte| {
        (hash ^ u64::from(byte)).wrapping_mul(0x0100_0000_01b3)
    })
}

/// The entries that keep `cookie`, at most `limit` bytes each.
fn split_session(cookie: &str, limit: usize) -> Result<Vec<Vec<u8>>, String> {
    if cookie.len() <= limit {
        return Ok(vec![cookie.as_bytes().to_vec()]);
    }
    let bytes = cookie.as_bytes();
    let (first, rest) = bytes.split_at(limit.saturating_sub(SPLIT_LINE));
    let count = 1 + rest.len().div_ceil(limit);
    if count > MAX_ENTRIES {
        return Err(privacy::SESSION_TOO_LARGE.to_owned());
    }
    let mut start = format!("{SPLIT_MARK}{count} {:016x}\n", checksum(cookie)).into_bytes();
    start.extend_from_slice(first);
    let mut entries = vec![start];
    entries.extend(rest.chunks(limit).map(<[u8]>::to_vec));
    Ok(entries)
}

/// What entries held before a write, by number.
type Previous = Vec<(usize, Option<Vec<u8>>)>;

fn build(store: &CredentialStore, key: &str, number: usize) -> Result<keyring_core::Entry, String> {
    store
        .build(SERVICE, &entry_key(key, number), None)
        .map_err(store_error)
}

/// Keeps `cookie` under `key` and returns what was there, so the caller can
/// roll the write back. A failed write restores it here.
fn write_session(
    store: &CredentialStore,
    key: &str,
    cookie: &str,
    limit: usize,
) -> Result<Previous, String> {
    let entries = split_session(cookie, limit)?;
    let mut previous = Previous::new();
    let written = entries
        .iter()
        .enumerate()
        // The first entry says how many there are, so it goes last.
        .rev()
        .try_for_each(|(number, secret)| {
            previous.push((number, write_secret(&build(store, key, number)?, secret)?));
            Ok(())
        });
    if let Err(error) = written {
        if restore_entries(store, key, previous).is_err() {
            log::warn!("could not restore a failed keyring write");
        }
        return Err(error);
    }
    // What a longer session left behind.
    for number in entries.len().max(1)..MAX_ENTRIES {
        let Ok(entry) = build(store, key, number) else {
            break;
        };
        let Ok(secret) = entry.get_secret() else {
            break;
        };
        if entry.delete_credential().is_err() {
            break;
        }
        previous.push((number, Some(secret)));
    }
    Ok(previous)
}

fn restore_entries(store: &CredentialStore, key: &str, previous: Previous) -> Result<(), String> {
    let mut result = Ok(());
    for (number, secret) in previous {
        let restored =
            build(store, key, number).and_then(|entry| restore_secret(&entry, secret.as_deref()));
        result = result.and(restored);
    }
    result
}

/// The session kept under `key`, put together from its entries.
fn session_in(store: &CredentialStore, key: &str) -> Result<Option<String>, String> {
    let read = |number| match build(store, key, number)?.get_secret() {
        Ok(secret) => Ok(Some(secret)),
        Err(keyring_core::Error::NoEntry) => Ok(None),
        Err(error) => Err(store_error(error)),
    };
    let text = |secret| String::from_utf8(secret).map_err(|_| DAMAGED.to_owned());
    let Some(first) = read(0)? else {
        return Ok(None);
    };
    let first = text(first)?;
    let Some(split) = first.strip_prefix(SPLIT_MARK) else {
        return Ok(Some(first));
    };
    let parsed = split.split_once('\n').and_then(|(line, start)| {
        let (count, sum) = line.split_once(' ')?;
        let count = count
            .parse::<usize>()
            .ok()
            .filter(|count| (2..=MAX_ENTRIES).contains(count))?;
        Some((count, u64::from_str_radix(sum, 16).ok()?, start))
    });
    let (count, sum, start) = parsed.ok_or(DAMAGED)?;
    let mut session = start.to_owned();
    for number in 1..count {
        session.push_str(&text(read(number)?.ok_or(DAMAGED)?)?);
    }
    if checksum(&session) != sum {
        return Err(DAMAGED.to_owned());
    }
    Ok(Some(session))
}

/// Writes `secret` into `entry` and returns what it held before, so the
/// caller can roll the write back. A failed write restores that value.
fn write_secret(entry: &keyring_core::Entry, secret: &[u8]) -> Result<Option<Vec<u8>>, String> {
    let previous = match entry.get_secret() {
        Ok(secret) => Some(secret),
        Err(keyring_core::Error::NoEntry) => None,
        Err(error) => return Err(store_error(error)),
    };
    if let Err(error) = entry.set_secret(secret) {
        if restore_secret(entry, previous.as_deref()).is_err() {
            log::warn!("could not restore a failed keyring write");
        }
        return Err(store_error(error));
    }
    Ok(previous)
}

fn restore_secret(entry: &keyring_core::Entry, previous: Option<&[u8]>) -> Result<(), String> {
    match previous {
        Some(secret) => entry.set_secret(secret).map_err(store_error),
        None => match entry.delete_credential() {
            Ok(()) | Err(keyring_core::Error::NoEntry) => Ok(()),
            Err(error) => Err(store_error(error)),
        },
    }
}

/// The session kept for an account. One that lost a part is as good as none:
/// a browser account reads a new one, any other has to sign in again.
pub async fn load_session(id: u32) -> Result<Option<String>, String> {
    match read_secret(session_key(id)).await {
        Err(error) if error == DAMAGED => {
            log::warn!("the stored session is damaged");
            Ok(None)
        }
        read => read,
    }
}

pub async fn delete_session(id: u32) -> Result<(), String> {
    delete_secret(session_key(id)).await
}

/// The session kept under `key`, if any.
async fn read_secret(key: String) -> Result<Option<String>, String> {
    with_store(move || {
        let store = credential_store().map_err(store_error)?;
        session_in(store.as_ref(), &key)
    })
    .await
}

/// Deletes the session under `key`; one already gone counts as deleted.
async fn delete_secret(key: String) -> Result<(), String> {
    with_store(move || {
        let store = credential_store().map_err(store_error)?;
        delete_from_store(store.as_ref(), &key)
    })
    .await
}

fn delete_from_store(store: &CredentialStore, key: &str) -> Result<(), String> {
    for number in 0..MAX_ENTRIES {
        match build(store, key, number)?.delete_credential() {
            Ok(()) => {}
            // The entries after the first are numbered without gaps.
            Err(keyring_core::Error::NoEntry) if number == 0 => {}
            Err(keyring_core::Error::NoEntry) => break,
            Err(error) => return Err(store_error(error)),
        }
    }
    Ok(())
}

/// The single account of older versions was `youtube-session`: move it
/// under account 1's key. Reads back the moved session before removing
/// the old entry, so a failure leaves it in place.
pub async fn migrate_legacy_session() -> Result<Option<String>, String> {
    if let Some(session) = load_session(1).await? {
        return Ok(Some(session));
    }
    let Some(cookie) = read_secret(COOKIE_KEY.to_owned()).await? else {
        return Ok(None);
    };
    save_session(1, cookie).await?;
    let back = load_session(1).await?;
    if back.is_some() {
        delete_secret(COOKIE_KEY.to_owned()).await?;
    }
    Ok(back)
}

#[cfg(test)]
mod tests;
