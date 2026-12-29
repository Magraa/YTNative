//! The fixed messages external errors become. A dependency's error text can
//! carry URLs, cookies, profile names or account data, so the interface and
//! the logs only ever show one of these.

/// TLS refused YouTube's certificate.
pub const UNTRUSTED_CERTIFICATE: &str = "Could not verify YouTube's certificate. Check the system date and any proxy or antivirus inspecting HTTPS, then retry.";

pub const YOUTUBE_RATE_LIMITED: &str = "YouTube is limiting requests. Retry later.";

/// Why a browser's YouTube session could not be read, or its sign-in window
/// did not end in one. They name no browser or profile.
pub const BROWSER_PROTECTED: &str = "This browser does not let other apps read its saved sign-in. Sign in through the separate window or a cookies.txt file instead.";
pub const BROWSER_BUSY: &str =
    "The browser is using its saved sign-in. Close it completely, then retry.";
pub const BROWSER_NOT_FOUND: &str =
    "This browser profile has no saved sign-in. Is the browser installed and used?";
pub const BROWSER_SIGNED_OUT: &str = "This browser profile is not signed in to YouTube. Sign in on youtube.com there first, then retry.";
pub const BROWSER_UNREADABLE: &str = "The browser's saved sign-in could not be read. Sign in through the separate window or a cookies.txt file instead.";
pub const BROWSER_KEYRING: &str =
    "Install python-secretstorage, unlock the desktop keyring, and retry browser sign-in.";
pub const YTDLP_MISSING: &str =
    "yt-dlp is missing, so the browser cannot be read. Install yt-dlp, then retry.";
pub const WINDOW_NOT_OPENED: &str = "The browser's sign-in window could not be opened.";
pub const WINDOW_SIGNED_OUT: &str = "The sign-in window closed before YouTube had finished signing you in. Retry, and wait for YouTube's home page to load before you close it.";
pub const SESSION_TOO_LARGE: &str =
    "This session is too large for the system keyring, so it cannot be kept there.";
pub const NOT_COOKIES_TXT: &str = "This is not a cookies.txt file (Netscape format).";
pub const COOKIES_SIGNED_OUT: &str = "These cookies have no signed-in YouTube session. Sign in to youtube.com before exporting them.";

pub fn safe_error(error: &str) -> String {
    if [
        UNTRUSTED_CERTIFICATE,
        "The system keyring could not complete the request. Unlock it and retry.",
        "The system keyring is locked. Unlock it to stay signed in.",
        "The system keyring is unavailable, so the session cannot be kept.",
        "The system keyring did not respond.",
        "The system keyring failed.",
        BROWSER_PROTECTED,
        BROWSER_BUSY,
        BROWSER_NOT_FOUND,
        BROWSER_SIGNED_OUT,
        BROWSER_UNREADABLE,
        BROWSER_KEYRING,
        YTDLP_MISSING,
        WINDOW_NOT_OPENED,
        WINDOW_SIGNED_OUT,
        SESSION_TOO_LARGE,
        NOT_COOKIES_TXT,
        COOKIES_SIGNED_OUT,
        "YouTube refused the request from this connection. Retry later.",
        YOUTUBE_RATE_LIMITED,
        "YouTube needs a valid session. Sign in again.",
        "The request timed out. Retry.",
        "YouTube returned an unreadable response. Retry.",
        "Could not complete the YouTube request. Retry.",
    ]
    .contains(&error)
    {
        return error.to_owned();
    }
    let error = error.to_ascii_lowercase();
    // rustls refused the certificate (see `innertube::Error`'s reqwest causes).
    if error.contains("invalid peer certificate") {
        UNTRUSTED_CERTIFICATE
    } else if error.contains("python-secretstorage") {
        BROWSER_KEYRING
    } else if error.contains("keyring") {
        "The system keyring could not complete the request. Unlock it and retry."
    } else if error.contains("bot") || error.contains("unusual traffic") {
        "YouTube refused the request from this connection. Retry later."
    } else if error.contains("rate limit") || error.contains("429") {
        YOUTUBE_RATE_LIMITED
    } else if error.contains("cookie")
        || error.contains("session")
        || error.contains("sign in")
        || error.contains("signed out")
        || error.contains("authentication")
    {
        "YouTube needs a valid session. Sign in again."
    } else if error.contains("timeout") || error.contains("timed out") {
        "The request timed out. Retry."
    } else if error.contains("json") || error.contains("deserialize") {
        "YouTube returned an unreadable response. Retry."
    } else {
        "Could not complete the YouTube request. Retry."
    }
    .to_owned()
}
