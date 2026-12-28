//! Looking up a video's streams ahead of its play, through yt-dlp.
//!
//! mpv's ytdl hook looks a video up when it opens it. Doing it here first,
//! for the video likely to be opened next, leaves nothing to wait for but
//! the stream itself. It is always signed out, takes the quick lookup
//! ([`QUICK_EXTRACTOR_ARGS`]) and ignores yt-dlp's own configuration, and
//! the answer stays in memory: stream links are never written or logged.

use std::ffi::OsString;
use std::process::Stdio;
use std::sync::LazyLock;
use std::time::Duration;

use tokio::io::{AsyncRead, AsyncReadExt};
use tokio::process::Command;
use ytnative_core::download::DownloadError;
use ytnative_core::links::is_video_id;

use crate::download::{classify_error, merge_error, own_process_group, stop_tree};
use crate::ytdlp::{self, QUICK_EXTRACTOR_ARGS, StreamUrls, YtdlLoaded, ytdl_loaded};

/// A lookup takes a few seconds; one this long will not be of use.
const LIMIT: Duration = Duration::from_secs(25);
/// yt-dlp's answer is a few hundred kilobytes.
const MAX_ANSWER: u64 = 16 * 1024 * 1024;
const MAX_ERRORS: u64 = 64 * 1024;

fn args(id: &str, resolution: u32) -> Vec<OsString> {
    [
        "--ignore-config",
        "--no-playlist",
        "--no-warnings",
        "--no-colors",
        "--extractor-args",
        QUICK_EXTRACTOR_ARGS,
        // What the player asks mpv's hook for: the best video at or below
        // the resolution with the best sound.
        "-f",
        "bv*+ba/b",
        "-S",
        &format!("res:{resolution}"),
        "-j",
        "--",
        &format!("https://www.youtube.com/watch?v={id}"),
    ]
    .map(OsString::from)
    .into()
}

/// Looks up the streams of the video `id`, the best at or below
/// `resolution`.
///
/// # Errors
///
/// What yt-dlp reported, as one of the fixed [`DownloadError`]s.
/// [`DownloadError::Interrupted`] is a lookup that took too long.
pub async fn look_up(id: &str, resolution: u32) -> Result<YtdlLoaded, DownloadError> {
    if !is_video_id(id) {
        return Err(DownloadError::Other);
    }
    let mut command = Command::new(ytdlp::program());
    command.args(args(id, resolution));
    run(command, LIMIT).await
}

/// Whether YouTube refuses streams it has just named. Some answers are like
/// that for good, and only another lookup helps (`YT-14`). A
/// small range of them is served all the same, so this asks for as much as
/// the player does and leaves at the status. Blocks on the network.
pub fn refused(streams: &StreamUrls) -> bool {
    static CLIENT: LazyLock<Option<reqwest::Client>> = LazyLock::new(|| {
        let timeout = Duration::from_secs(5);
        ytnative_http::client(timeout, timeout, reqwest::redirect::Policy::none())
    });
    let Some(client) = CLIENT.as_ref() else {
        return false;
    };
    let last = streams
        .request_size
        .map_or_else(String::new, |size| (size - 1).to_string());
    let mut request = client
        .get(&streams.primary_url)
        .header("Range", format!("bytes=0-{last}"));
    if let Some(agent) = &streams.user_agent {
        request = request.header("User-Agent", agent);
    }
    ytnative_http::send(request).is_ok_and(|response| response.status().as_u16() == 403)
}

async fn run(mut command: Command, limit: Duration) -> Result<YtdlLoaded, DownloadError> {
    command
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .kill_on_drop(true);
    // No console window, and below the priority of the video playing.
    #[cfg(windows)]
    command.creation_flags(0x0800_0000 | 0x0000_4000); // CREATE_NO_WINDOW | BELOW_NORMAL_PRIORITY_CLASS
    own_process_group(&mut command);
    let mut child = command.spawn().map_err(|error| match error.kind() {
        std::io::ErrorKind::NotFound => DownloadError::YtdlpMissing,
        _ => DownloadError::Other,
    })?;
    let stdout = child.stdout.take().ok_or(DownloadError::Other)?;
    let stderr = child.stderr.take().ok_or(DownloadError::Other)?;
    let finished = tokio::time::timeout(limit, async {
        // Both at once: a full pipe nobody reads would hold yt-dlp up.
        let (answer, errors) = tokio::join!(read(stdout, MAX_ANSWER), read(stderr, MAX_ERRORS));
        (child.wait().await, answer, errors)
    })
    .await;
    let Ok((status, answer, errors)) = finished else {
        stop_tree(&mut child).await;
        return Err(DownloadError::Interrupted);
    };
    if !status.is_ok_and(|status| status.success()) {
        return Err(reported(&errors));
    }
    // Hundreds of kilobytes of JSON, off the runtime's own threads.
    tokio::task::spawn_blocking(move || ytdl_loaded(&answer))
        .await
        .map_err(|_| DownloadError::Other)
}

/// Reads a pipe to its end, keeping at most `limit` bytes of it.
async fn read(mut pipe: impl AsyncRead + Unpin, limit: u64) -> String {
    let mut kept = Vec::new();
    let _ = (&mut pipe).take(limit).read_to_end(&mut kept).await;
    let _ = tokio::io::copy(&mut pipe, &mut tokio::io::sink()).await;
    String::from_utf8_lossy(&kept).into_owned()
}

/// The most specific of the errors yt-dlp printed.
fn reported(errors: &str) -> DownloadError {
    errors
        .lines()
        .filter(|line| line.contains("ERROR:"))
        .fold(None, |previous, line| {
            merge_error(previous, classify_error(line))
        })
        .unwrap_or(DownloadError::Other)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_link_is_the_last_argument_and_never_an_option() {
        let args = args("-abcdefghij", 720);
        let args: Vec<_> = args.iter().map(|arg| arg.to_str().unwrap()).collect();
        assert_eq!(
            args[args.len() - 2..],
            ["--", "https://www.youtube.com/watch?v=-abcdefghij"]
        );
        assert!(args.contains(&"--ignore-config"));
        assert!(args.contains(&"res:720"));
        assert!(!args.iter().any(|arg| arg.contains("cookies")));
    }

    #[test]
    fn a_specific_error_is_kept_over_the_general_one_after_it() {
        assert_eq!(
            reported("WARNING: x\nERROR: Private video\nERROR: gave up"),
            DownloadError::Unavailable
        );
        assert_eq!(
            reported("ERROR: Sign in to confirm you're not a bot"),
            DownloadError::BotCheck
        );
        assert_eq!(reported("no reason given"), DownloadError::Other);
    }

    #[tokio::test]
    async fn only_a_video_id_reaches_yt_dlp() {
        for id in ["", "--exec=calc", "https://example.invalid/", "short"] {
            assert_eq!(look_up(id, 1080).await.unwrap_err(), DownloadError::Other);
        }
    }

    #[tokio::test]
    async fn a_missing_program_and_one_that_hangs_are_told_apart() {
        let missing = Command::new("ytnative-no-such-program");
        assert_eq!(
            run(missing, LIMIT).await.unwrap_err(),
            DownloadError::YtdlpMissing
        );

        #[cfg(windows)]
        let hanging = {
            let mut command = Command::new("ping");
            command.args(["-n", "30", "127.0.0.1"]);
            command
        };
        #[cfg(not(windows))]
        let hanging = {
            let mut command = Command::new("sleep");
            command.arg("30");
            command
        };
        let started = std::time::Instant::now();
        assert_eq!(
            run(hanging, Duration::from_millis(200)).await.unwrap_err(),
            DownloadError::Interrupted
        );
        assert!(started.elapsed() < Duration::from_secs(15));
    }

    /// The real thing: the quick lookup of a public video gives streams the
    /// player can open directly, and says what the watch page needs.
    #[tokio::test]
    #[ignore = "live: runs yt-dlp against YouTube"]
    async fn live_quick_lookup_gives_direct_streams() {
        let loaded = look_up("jNQXAC9IVRw", 1080).await.unwrap();
        let streams = loaded.streams.expect("direct streams");
        assert!(streams.audio_url.is_some());
        assert!(streams.request_size.is_some());
        tokio::task::spawn_blocking(move || refused(&streams))
            .await
            .unwrap();
        assert!(!loaded.resolutions.is_empty());
        let video = loaded.video.expect("the video's details");
        assert_eq!(video.id, "jNQXAC9IVRw");
        assert!(video.channel_id.is_some() && video.views.is_some());
    }
}
