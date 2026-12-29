//! Talking to YouTube through yt-dlp, the most closely maintained
//! extractor there is: playback hands the watch link to mpv, whose ytdl
//! hook runs yt-dlp for the streams (its answer comes back here through
//! [`ytdl_loaded`]). When YouTube changes something, updating yt-dlp
//! fixes YTNative without a release. Search and everything else go
//! through InnerTube instead (`src/innertube.rs`).

use std::cmp::Reverse;
use std::collections::HashMap;
use std::fmt;
use std::path::Path;
use std::sync::LazyLock;

use serde::Deserialize;

use ytnative_core::model::{Resolution, Video};

/// Safety margin before YouTube's signed stream expiry to avoid mid-load 403s.
const EXPIRY_MARGIN_SECS: i64 = 120;

/// yt-dlp's `--extractor-args` for the quick lookup. It asks one of
/// YouTube's players instead of several and leaves out the lists of the
/// same streams in other wrappings, which takes about half the time and
/// gives the same picture and sound. It has no automatic captions and no
/// live streams: those take the ordinary lookup, and so does a video whose
/// quick lookup failed.
pub const QUICK_EXTRACTOR_ARGS: &str =
    "youtube:player_client=visionos;skip=hls,dash,translated_subs";

/// The yt-dlp in a `yt-dlp` folder beside this program, if there is one.
/// `scripts/update-yt-dlp.ps1` puts yt-dlp's unpacked edition there. It
/// starts about a second sooner than the usual single file, which unpacks
/// itself at every start.
pub fn beside_app() -> Option<&'static str> {
    static BESIDE: LazyLock<Option<String>> =
        LazyLock::new(|| in_folder(std::env::current_exe().ok()?.parent()?));
    BESIDE.as_deref()
}

/// The yt-dlp to run: the one [`beside_app`], or else the one on `PATH`.
pub fn program() -> &'static str {
    beside_app().unwrap_or("yt-dlp")
}

fn in_folder(folder: &Path) -> Option<String> {
    let name = format!("yt-dlp{}", std::env::consts::EXE_SUFFIX);
    let program = folder.join("yt-dlp").join(name);
    // mpv takes a list of programs with this between them.
    let separator = if cfg!(windows) { ';' } else { ':' };
    program
        .is_file()
        .then(|| program.to_str().map(str::to_owned))
        .flatten()
        .filter(|path| !path.contains(separator))
}

/// Direct HTTPS media stream URLs extracted by yt-dlp for fast in-memory reuse
/// when switching back to an inactive video tab. Never persisted or logged.
#[derive(Clone, PartialEq, Eq)]
pub struct StreamUrls {
    /// Primary media URL (combined, video-only DASH, or audio-only).
    pub primary_url: String,
    /// Separate audio stream URL when DASH splits video and audio.
    pub audio_url: Option<String>,
    /// Optional HTTP `User-Agent` header yt-dlp attached to the streams.
    pub user_agent: Option<String>,
    /// The most bytes to ask for at a time, when yt-dlp gives a limit.
    pub request_size: Option<u64>,
    /// Earliest Unix timestamp (seconds) when any stream URL expires.
    pub expires_at: i64,
}

impl StreamUrls {
    /// Whether these URLs still have enough lifetime left to open reliably.
    #[must_use]
    pub fn is_fresh(&self, now: i64) -> bool {
        self.expires_at.saturating_sub(now) > EXPIRY_MARGIN_SECS
    }

    /// The same without the picture, when its sound is a stream of its own.
    #[must_use]
    pub fn sound_only(mut self) -> Self {
        if let Some(audio) = self.audio_url.take() {
            self.primary_url = audio;
        }
        self
    }
}

impl fmt::Debug for StreamUrls {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("StreamUrls")
            .field("has_audio", &self.audio_url.is_some())
            .field("has_user_agent", &self.user_agent.is_some())
            .field("expires_at", &self.expires_at)
            .finish()
    }
}

/// Everything the watch page takes from yt-dlp's answer, in one parse.
#[derive(Clone, Debug, Default)]
pub struct YtdlLoaded {
    pub video: Option<Video>,
    pub resolutions: Vec<Resolution>,
    pub streams: Option<StreamUrls>,
    /// When YouTube starts serving `streams`, in Unix seconds: it answers
    /// 403 before that. mpv's hook waits for it itself.
    pub available_at: Option<i64>,
}

#[derive(Deserialize)]
struct Entry {
    id: Option<String>,
    title: Option<String>,
    channel: Option<String>,
    channel_id: Option<String>,
    uploader: Option<String>,
    duration: Option<f64>,
    view_count: Option<u64>,
    live_status: Option<String>,
    /// Unix seconds; only in a full (not flat) answer.
    timestamp: Option<i64>,
    url: Option<String>,
    protocol: Option<String>,
    #[serde(default)]
    http_headers: HashMap<String, String>,
    available_at: Option<f64>,
    downloader_options: Option<DownloaderOptions>,
    #[serde(default)]
    requested_formats: Vec<RequestedFormat>,
    /// The offered streams; only in a full (not flat) answer.
    #[serde(default)]
    formats: Vec<Format>,
}

#[derive(Deserialize)]
struct RequestedFormat {
    url: Option<String>,
    protocol: Option<String>,
    vcodec: Option<String>,
    acodec: Option<String>,
    #[serde(default)]
    http_headers: HashMap<String, String>,
    available_at: Option<f64>,
    downloader_options: Option<DownloaderOptions>,
}

/// The part of yt-dlp's advice to its own downloader that playback needs.
#[derive(Clone, Copy, Deserialize)]
struct DownloaderOptions {
    http_chunk_size: Option<u64>,
}

impl Entry {
    /// The video this entry describes, when it is one.
    fn into_video(self) -> Option<Video> {
        let id = self.id.filter(|id| ytnative_core::links::is_video_id(id))?;
        Some(Video {
            id,
            title: self.title.unwrap_or_default(),
            channel: self.channel.or(self.uploader),
            channel_avatar: None,
            channel_id: self.channel_id.filter(|id| id.starts_with("UC")),
            duration: self.duration,
            views: self.view_count,
            live: self.live_status.as_deref() == Some("is_live"),
            members_only: None,
            published_at: self.timestamp,
            published: None,
            short: false,
        })
    }
}

/// Everything the watch page takes from yt-dlp's answer, in one parse of
/// it: the video's details (what a video opened from a link lacks until it
/// loads), the resolutions it offers, and the direct HTTPS stream URLs when
/// suitable for in-memory reuse. The JSON can be megabytes; reading it twice
/// on the interface's thread would hitch a frame.
pub fn ytdl_loaded(json: &str) -> YtdlLoaded {
    let mut entry: Entry = match serde_json::from_str(json) {
        Ok(entry) => entry,
        Err(error) => {
            log::warn!("could not read yt-dlp's answer: {error}");
            return YtdlLoaded::default();
        }
    };
    let resolutions = resolutions_from(std::mem::take(&mut entry.formats));
    let streams = streams_from(&entry);
    let available_at = entry
        .requested_formats
        .iter()
        .map(|format| format.available_at)
        .chain([entry.available_at])
        .flatten()
        .map(|at| at.ceil() as i64)
        .max();
    YtdlLoaded {
        video: entry.into_video(),
        resolutions,
        streams,
        available_at,
    }
}

fn streams_from(entry: &Entry) -> Option<StreamUrls> {
    if entry.live_status.as_deref() == Some("is_live") {
        return None;
    }
    if !entry.requested_formats.is_empty() {
        return match entry.requested_formats.as_slice() {
            [single] => direct_https_stream(
                single.url.as_deref(),
                single.protocol.as_deref(),
                &single.http_headers,
                &entry.http_headers,
                single.downloader_options,
            ),
            [first, second] => {
                let first_video = has_codec(first.vcodec.as_deref());
                let second_video = has_codec(second.vcodec.as_deref());
                let first_audio = has_codec(first.acodec.as_deref());
                let second_audio = has_codec(second.acodec.as_deref());
                let (primary, audio) = if first_video && !second_video && second_audio {
                    (first, second)
                } else if second_video && !first_video && first_audio {
                    (second, first)
                } else {
                    return None;
                };
                let primary_stream = direct_https_stream(
                    primary.url.as_deref(),
                    primary.protocol.as_deref(),
                    &primary.http_headers,
                    &entry.http_headers,
                    primary.downloader_options,
                )?;
                let audio_stream = direct_https_stream(
                    audio.url.as_deref(),
                    audio.protocol.as_deref(),
                    &audio.http_headers,
                    &entry.http_headers,
                    audio.downloader_options,
                )?;
                Some(StreamUrls {
                    primary_url: primary_stream.primary_url,
                    audio_url: Some(audio_stream.primary_url),
                    user_agent: primary_stream.user_agent.or(audio_stream.user_agent),
                    // One option covers both streams, so the smaller limit.
                    request_size: [primary_stream.request_size, audio_stream.request_size]
                        .into_iter()
                        .flatten()
                        .min(),
                    expires_at: primary_stream.expires_at.min(audio_stream.expires_at),
                })
            }
            _ => None,
        };
    }
    direct_https_stream(
        entry.url.as_deref(),
        entry.protocol.as_deref(),
        &entry.http_headers,
        &entry.http_headers,
        entry.downloader_options,
    )
}

fn has_codec(codec: Option<&str>) -> bool {
    codec.is_some_and(|value| !value.is_empty() && value != "none")
}

fn direct_https_stream(
    url: Option<&str>,
    protocol: Option<&str>,
    headers: &HashMap<String, String>,
    fallback_headers: &HashMap<String, String>,
    options: Option<DownloaderOptions>,
) -> Option<StreamUrls> {
    if protocol != Some("https") {
        return None;
    }
    let url = url.filter(|url| url.starts_with("https://"))?;
    let expires_at = parse_url_expire(url)?;
    let user_agent = find_user_agent(headers).or_else(|| find_user_agent(fallback_headers));
    Some(StreamUrls {
        primary_url: url.to_owned(),
        audio_url: None,
        user_agent,
        request_size: options
            .and_then(|options| options.http_chunk_size)
            .filter(|size| *size > 0),
        expires_at,
    })
}

fn find_user_agent(headers: &HashMap<String, String>) -> Option<String> {
    headers
        .iter()
        .find(|(key, value)| key.eq_ignore_ascii_case("user-agent") && !value.is_empty())
        .map(|(_, value)| value.clone())
}

/// Parses YouTube's signed `expire=<unix_seconds>` parameter from either the
/// query string (`?expire=...`) or a path segment (`/expire/<unix_seconds>`).
fn parse_url_expire(url: &str) -> Option<i64> {
    if let Some((_, query)) = url.split_once('?') {
        let query = query.split('#').next().unwrap_or(query);
        for pair in query.split('&') {
            if let Some(value) = pair.strip_prefix("expire=")
                && let Ok(ts) = value.parse::<i64>()
                && ts > 0
            {
                return Some(ts);
            }
        }
    }
    let path = url.split(['?', '#']).next().unwrap_or(url);
    let mut segments = path.split('/');
    while let Some(segment) = segments.next() {
        if segment == "expire"
            && let Some(value) = segments.next()
            && let Ok(ts) = value.parse::<i64>()
            && ts > 0
        {
            return Some(ts);
        }
    }
    None
}

#[derive(Deserialize)]
struct Format {
    width: Option<u32>,
    height: Option<u32>,
    fps: Option<f64>,
    vcodec: Option<String>,
}

/// The resolutions a video offers, highest first, each with its best frame
/// rate. Audio-only formats and storyboards (`vcodec` "none") are left out.
fn resolutions_from(formats: Vec<Format>) -> Vec<Resolution> {
    let mut resolutions: Vec<Resolution> = Vec::new();
    for format in formats {
        if format.vcodec.as_deref().is_none_or(|codec| codec == "none") {
            continue;
        }
        let Some(height) = format.height else {
            continue;
        };
        let fps = format.fps.unwrap_or(0.0).round() as u32;
        let resolution = Resolution::from_size(format.width.unwrap_or(height), height, fps);
        match resolutions
            .iter_mut()
            .find(|known| known.lines == resolution.lines)
        {
            Some(known) => known.fps = known.fps.max(resolution.fps),
            None => resolutions.push(resolution),
        }
    }
    resolutions.sort_by_key(|resolution| Reverse(resolution.lines));
    resolutions
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_yt_dlp_beside_the_app_is_the_one_to_run() {
        let exe = std::env::current_exe().unwrap();
        let folder = exe.with_file_name(format!("beside, the app {}", std::process::id()));
        let tool = folder.join("yt-dlp");
        std::fs::create_dir_all(&tool).unwrap();
        assert_eq!(in_folder(&folder), None, "an empty folder has none to run");

        let program = tool.join(format!("yt-dlp{}", std::env::consts::EXE_SUFFIX));
        std::fs::write(&program, "").unwrap();
        let found = in_folder(&folder);
        std::fs::remove_dir_all(&folder).unwrap();
        assert_eq!(found.as_deref(), program.to_str());
        // Test programs have none beside them.
        assert_eq!(super::program(), "yt-dlp");
    }

    #[test]
    fn sound_only_leaves_out_a_separate_picture() {
        let streams = StreamUrls {
            primary_url: "https://video.example.invalid/picture".to_owned(),
            audio_url: Some("https://video.example.invalid/sound".to_owned()),
            user_agent: Some("agent".to_owned()),
            request_size: Some(1024),
            expires_at: 2_000_000_000,
        };
        let sound = streams.clone().sound_only();
        assert_eq!(sound.primary_url, "https://video.example.invalid/sound");
        assert_eq!(sound.audio_url, None);
        assert_eq!(sound.user_agent, streams.user_agent);
        assert_eq!(sound.request_size, streams.request_size);
        // One stream with both has no sound of its own to pick.
        assert_eq!(sound.clone().sound_only(), sound);
    }

    #[test]
    fn resolutions_from_formats() {
        let json = r#"{"id": "dQw4w9WgXcQ", "formats": [
            {"format_id": "sb0", "vcodec": "none", "acodec": "none", "width": 160, "height": 90},
            {"format_id": "251", "vcodec": "none", "acodec": "opus"},
            {"format_id": "134", "vcodec": "avc1", "width": 640, "height": 360, "fps": 30},
            {"format_id": "247", "vcodec": "vp9", "width": 1280, "height": 720, "fps": 30},
            {"format_id": "302", "vcodec": "vp9", "width": 1280, "height": 720, "fps": 60},
            {"format_id": "303", "vcodec": "vp9", "width": 1920, "height": 1080, "fps": 59.94},
            {"format_id": "18", "vcodec": "avc1", "acodec": "mp4a", "width": 640, "height": 360}
        ]}"#;
        let labels: Vec<String> = ytdl_loaded(json)
            .resolutions
            .into_iter()
            .map(Resolution::label)
            .collect();
        assert_eq!(labels, ["1080p60", "720p60", "360p"]);
    }

    #[test]
    fn details_of_a_linked_video() {
        let json = r#"{"id": "dQw4w9WgXcQ", "title": "Never Gonna Give You Up",
                       "channel": "Rick Astley", "channel_id": "UCuAXFkgsw1L7xaCfnd5JJOw",
                       "duration": 213, "view_count": 1700000000, "timestamp": 1256453463,
                       "live_status": "not_live", "formats": []}"#;
        let video = ytdl_loaded(json).video.unwrap();
        assert_eq!(video.title, "Never Gonna Give You Up");
        assert_eq!(
            video.channel_id.as_deref(),
            Some("UCuAXFkgsw1L7xaCfnd5JJOw")
        );
        assert_eq!(video.duration, Some(213.0));
        assert_eq!(video.published_at, Some(1_256_453_463));
        assert_eq!(ytdl_loaded("{}").video, None);
    }

    #[test]
    fn vertical_videos_by_their_smaller_side() {
        let json = r#"{"formats": [
            {"vcodec": "vp9", "width": 1080, "height": 1920, "fps": 30},
            {"vcodec": "vp9", "width": 720, "height": 1280, "fps": 30}
        ]}"#;
        let lines: Vec<u32> = ytdl_loaded(json)
            .resolutions
            .iter()
            .map(|r| r.lines)
            .collect();
        assert_eq!(lines, [1080, 720]);
        assert!(ytdl_loaded("not json").resolutions.is_empty());
    }

    #[test]
    fn extracts_split_dash_https_streams_with_earliest_expiry_and_redacted_debug() {
        let json = r#"{
            "id": "dQw4w9WgXcQ",
            "live_status": "not_live",
            "requested_formats": [
                {
                    "url": "https://rr1.example.invalid/videoplayback?expire=1800000500&itag=248",
                    "protocol": "https",
                    "vcodec": "vp9",
                    "acodec": "none",
                    "http_headers": {"User-Agent": "TestUA/1.0"}
                },
                {
                    "url": "https://rr2.example.invalid/videoplayback/expire/1800000200/itag/251",
                    "protocol": "https",
                    "vcodec": "none",
                    "acodec": "opus"
                }
            ]
        }"#;
        let streams = ytdl_loaded(json).streams.expect("split streams");
        assert_eq!(
            streams.primary_url,
            "https://rr1.example.invalid/videoplayback?expire=1800000500&itag=248"
        );
        assert_eq!(
            streams.audio_url.as_deref(),
            Some("https://rr2.example.invalid/videoplayback/expire/1800000200/itag/251")
        );
        assert_eq!(streams.user_agent.as_deref(), Some("TestUA/1.0"));
        assert_eq!(streams.expires_at, 1_800_000_200);
        assert!(streams.is_fresh(1_800_000_000));
        assert!(!streams.is_fresh(1_800_000_100));

        let debug = format!("{streams:?}");
        assert!(!debug.contains("example.invalid"));
        assert!(!debug.contains("TestUA"));
    }

    #[test]
    fn reads_when_streams_open_and_how_much_to_ask_for_at_once() {
        let json = r#"{
            "live_status": "not_live",
            "requested_formats": [
                {
                    "url": "https://rr1.example.invalid/videoplayback?expire=1800000500",
                    "protocol": "https", "vcodec": "av01", "acodec": "none",
                    "available_at": 1700000007.2,
                    "downloader_options": {"http_chunk_size": 20971520}
                },
                {
                    "url": "https://rr2.example.invalid/videoplayback?expire=1800000500",
                    "protocol": "https", "vcodec": "none", "acodec": "opus",
                    "available_at": 1700000004,
                    "downloader_options": {"http_chunk_size": 10485760}
                }
            ]
        }"#;
        let loaded = ytdl_loaded(json);
        assert_eq!(loaded.available_at, Some(1_700_000_008));
        assert_eq!(loaded.streams.unwrap().request_size, Some(10_485_760));

        // yt-dlp leaves either out, or writes it as null.
        let bare = ytdl_loaded(
            r#"{
            "url": "https://rr1.example.invalid/videoplayback?expire=1800000500",
            "protocol": "https", "available_at": null, "downloader_options": null
        }"#,
        );
        assert_eq!(bare.available_at, None);
        assert_eq!(bare.streams.unwrap().request_size, None);
    }

    #[test]
    fn skips_live_non_https_and_missing_expiry_streams() {
        let live = r#"{
            "live_status": "is_live",
            "url": "https://rr1.example.invalid/videoplayback?expire=1800000500",
            "protocol": "https"
        }"#;
        assert!(ytdl_loaded(live).streams.is_none());

        let hls = r#"{
            "live_status": "not_live",
            "url": "https://manifest.example.invalid/index.m3u8?expire=1800000500",
            "protocol": "m3u8_native"
        }"#;
        assert!(ytdl_loaded(hls).streams.is_none());

        let no_expire = r#"{
            "live_status": "not_live",
            "url": "https://rr1.example.invalid/videoplayback?itag=18",
            "protocol": "https"
        }"#;
        assert!(ytdl_loaded(no_expire).streams.is_none());
    }
}
