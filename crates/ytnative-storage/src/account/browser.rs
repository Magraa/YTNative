//! Reading a browser's YouTube cookies through yt-dlp, which knows each
//! browser's database and encryption.
//!
//! yt-dlp is asked to describe an entry it is handed ([`ENTRY`]) instead of a
//! video: it opens the browser, answers with the cookies it would send to
//! that address, and never goes online. The entry goes in and the cookies
//! come back through pipes, so nothing is written to disk and nothing shows
//! in the list of running programs.

use std::process::Stdio;
use std::time::Duration;

use tokio::io::AsyncWriteExt as _;
use tokio::process::Command;
use ytnative_core::privacy;

use super::{is_signed_in, split_browser, ytdl_browser_spec};

/// What yt-dlp describes: YouTube's address, as if already looked up.
const ENTRY: &str = r#"{"id":"session","title":"session","extractor":"ytnative","extractor_key":"Generic","webpage_url":"https://www.youtube.com/","url":"https://www.youtube.com/","ext":"mp4"}"#;
/// A desktop keyring may ask for its password before yt-dlp can go on.
const READ_LIMIT: Duration = Duration::from_secs(120);
const TIMED_OUT: &str = "The request timed out. Retry.";

/// The keyrings to try for `browser`, by yt-dlp's names; the empty one is
/// yt-dlp's own guess. Chromium-based browsers on Linux encrypt cookies with
/// a key kept in the desktop keyring. yt-dlp guesses which from the desktop,
/// and guesses wrong on Hyprland and other window managers.
fn keyrings(browser: &str) -> &'static [&'static str] {
    if cfg!(target_os = "linux") && browser != "firefox" {
        &["", "gnomekeyring", "kwallet6", "kwallet5", "basictext"]
    } else {
        &[""]
    }
}

/// The signed-in YouTube session of `spec` (`browser` or `browser:profile`)
/// as a `Cookie` header, and the keyring that opened it.
pub(super) async fn read(
    program: &str,
    spec: &str,
) -> Result<(String, &'static str), &'static str> {
    let (browser, profile) = split_browser(spec);
    let mut failure = privacy::BROWSER_SIGNED_OUT;
    for keyring in keyrings(&browser) {
        match ask(
            program,
            &ytdl_browser_spec(&browser, keyring, profile.as_deref()),
        )
        .await
        {
            Ok(answer) => {
                let header = youtube_header(&answer.cookies);
                if is_signed_in(&header) {
                    return Ok((header, keyring));
                }
                if answer.no_keyring {
                    failure = privacy::BROWSER_KEYRING;
                }
            }
            Err(error) => failure = error,
        }
    }
    // What yt-dlp says is its own text: it is matched for the known failures
    // but never logged, since what else it carries is not ours to vouch for.
    log::warn!("reading browser cookies failed");
    Err(failure)
}

struct Answer {
    /// yt-dlp's list of the cookies for YouTube.
    cookies: String,
    /// A keyring was needed, and the module that opens it is not installed.
    no_keyring: bool,
}

async fn ask(program: &str, browser: &str) -> Result<Answer, &'static str> {
    let mut command = Command::new(program);
    // The release build is a GUI app on Windows; without this flag every
    // import would flash a console window.
    #[cfg(windows)]
    command.creation_flags(0x0800_0000); // CREATE_NO_WINDOW
    let mut child = command
        .args(["--ignore-config", "--no-colors", "--cookies-from-browser"])
        .arg(browser)
        .args(["--load-info-json", "-", "-j"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .kill_on_drop(true)
        .spawn()
        .map_err(|error| match error.kind() {
            std::io::ErrorKind::NotFound => privacy::YTDLP_MISSING,
            _ => privacy::BROWSER_UNREADABLE,
        })?;
    if let Some(mut stdin) = child.stdin.take() {
        // yt-dlp leaves without reading it when the browser cannot be opened;
        // its answer says why.
        let _ = stdin.write_all(ENTRY.as_bytes()).await;
    }
    let output = tokio::time::timeout(READ_LIMIT, child.wait_with_output())
        .await
        .map_err(|_| TIMED_OUT)?
        .map_err(|_| privacy::BROWSER_UNREADABLE)?;
    let errors = String::from_utf8_lossy(&output.stderr);
    if !output.status.success() {
        return Err(failure(&errors));
    }
    Ok(Answer {
        cookies: cookies_field(&output.stdout).ok_or(privacy::BROWSER_UNREADABLE)?,
        no_keyring: errors.contains("secretstorage not available"),
    })
}

/// What a failure to open the browser means, from what yt-dlp printed.
fn failure(errors: &str) -> &'static str {
    // Chrome and most browsers made from it seal their cookies on Windows so
    // that only the browser itself opens them.
    if errors.contains("decrypt with DPAPI") {
        privacy::BROWSER_PROTECTED
    } else if errors.contains("Could not copy Chrome cookie database") {
        privacy::BROWSER_BUSY
    } else if errors.contains("could not find") && errors.contains("cookies database") {
        privacy::BROWSER_NOT_FOUND
    } else if errors.contains("secretstorage not available") {
        privacy::BROWSER_KEYRING
    } else {
        privacy::BROWSER_UNREADABLE
    }
}

/// The cookies in yt-dlp's answer; empty when the browser has none for
/// YouTube.
fn cookies_field(answer: &[u8]) -> Option<String> {
    #[derive(serde::Deserialize)]
    struct Entry {
        #[serde(default)]
        cookies: Option<String>,
    }
    serde_json::from_slice::<Entry>(answer)
        .ok()
        .map(|entry| entry.cookies.unwrap_or_default())
}

/// The `Cookie` header made of the `.youtube.com` cookies for every path, out
/// of yt-dlp's `name=value; Domain=…; Path=…; Secure; Expires=…; name=…`.
fn youtube_header(cookies: &str) -> String {
    struct Cookie<'a> {
        name: &'a str,
        value: &'a str,
        youtube: bool,
        root: bool,
    }
    let mut found: Vec<Cookie<'_>> = Vec::new();
    for part in cookies.split("; ") {
        let (key, value) = part.split_once('=').unwrap_or((part, ""));
        match (key, found.last_mut()) {
            ("Domain", Some(cookie)) => cookie.youtube = value == ".youtube.com",
            ("Path", Some(cookie)) => cookie.root = value == "/",
            ("Expires" | "Version" | "Secure", Some(_)) | ("", _) => {}
            _ => found.push(Cookie {
                name: key,
                value,
                youtube: false,
                root: false,
            }),
        }
    }
    found
        .iter()
        .filter(|cookie| cookie.youtube && cookie.root)
        .map(|cookie| format!("{}={}", cookie.name, unquoted(cookie.value)))
        .collect::<Vec<_>>()
        .join("; ")
}

/// Undoes the quoting Python gives a cookie's value: quotes around it, a
/// backslash before a quote or another backslash, and `\073` for a character
/// that would end the value.
fn unquoted(value: &str) -> String {
    let Some(inner) = value
        .strip_prefix('"')
        .and_then(|value| value.strip_suffix('"'))
    else {
        return value.to_owned();
    };
    let mut plain = String::with_capacity(inner.len());
    let mut rest = inner;
    while let Some(at) = rest.find('\\') {
        plain.push_str(&rest[..at]);
        rest = &rest[at + 1..];
        let octal = rest
            .get(..3)
            .and_then(|digits| u8::from_str_radix(digits, 8).ok());
        if let Some(byte) = octal {
            plain.push(char::from(byte));
            rest = &rest[3..];
        } else if let Some(escaped) = rest.chars().next() {
            plain.push(escaped);
            rest = &rest[escaped.len_utf8()..];
        }
    }
    plain.push_str(rest);
    plain
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_youtubes_own_cookies_make_the_header() {
        let cookies = "SAPISID=\"synthetic/sap-1\"; Domain=.youtube.com; Path=/; Secure; \
                       Expires=1801064544; SID=synthetic.sid; Domain=.youtube.com; Path=/; \
                       PATHED=skipped; Domain=.youtube.com; Path=/feed; \
                       HOST=skipped; Domain=www.youtube.com; Path=/; Secure; \
                       PREF=\"f4=4&tz=UTC\"; Domain=.youtube.com; Path=/; Secure";
        assert_eq!(
            youtube_header(cookies),
            "SAPISID=synthetic/sap-1; SID=synthetic.sid; PREF=f4=4&tz=UTC"
        );
        assert_eq!(youtube_header(""), "");
    }

    #[test]
    fn quoted_values_come_back_as_the_browser_kept_them() {
        assert_eq!(unquoted("plain=="), "plain==");
        assert_eq!(unquoted(r#""a\073b\054c""#), "a;b,c");
        assert_eq!(unquoted(r#""say \"hi\" \\ bye""#), r#"say "hi" \ bye"#);
        assert_eq!(unquoted(r#""ends with \""#), "ends with ");
        assert_eq!(unquoted("\""), "\"");
    }

    #[test]
    fn each_failure_yt_dlp_reports_has_its_own_message() {
        for (printed, message) in [
            (
                "ERROR: Failed to decrypt with DPAPI. See  https://example.invalid",
                privacy::BROWSER_PROTECTED,
            ),
            (
                "ERROR: Could not copy Chrome cookie database. See  https://example.invalid",
                privacy::BROWSER_BUSY,
            ),
            (
                "ERROR: could not find firefox cookies database in 'C:\\private\\path'",
                privacy::BROWSER_NOT_FOUND,
            ),
            (
                "WARNING: secretstorage not available as the module is not installed",
                privacy::BROWSER_KEYRING,
            ),
            ("Traceback: private detail", privacy::BROWSER_UNREADABLE),
        ] {
            assert_eq!(failure(printed), message);
            // The message reaches the interface as it is.
            assert_eq!(privacy::safe_error(message), message);
        }
    }

    #[test]
    fn an_answer_without_cookies_is_a_signed_out_browser() {
        assert_eq!(cookies_field(br#"{"id":"session"}"#).as_deref(), Some(""));
        assert_eq!(
            cookies_field(br#"{"cookies":"A=1; Domain=.youtube.com"}"#).as_deref(),
            Some("A=1; Domain=.youtube.com")
        );
        assert_eq!(cookies_field(b"not json"), None);
    }

    #[tokio::test]
    async fn a_missing_yt_dlp_says_so() {
        assert_eq!(
            read("ytnative-no-such-program", "firefox:synthetic").await,
            Err(privacy::YTDLP_MISSING)
        );
    }
}
