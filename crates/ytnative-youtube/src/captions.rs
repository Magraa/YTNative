//! YouTube's captions for a stream that comes without them.
//!
//! The quick lookup names no captions, and the complete one takes seconds.
//! These come beside the video instead: the tracks from one request, and a
//! track's text when it is shown. Signed out, and in memory only.

use crate::extras::timed_text;
use crate::innertube::Client;
pub use crate::innertube::watch::CaptionTrack;

/// The captions the video `id` offers. For each of `languages` (base codes)
/// that has no track of its own there is a translation, when YouTube makes
/// one.
///
/// # Errors
///
/// A fixed message.
pub async fn tracks(
    client: &Client,
    id: &str,
    languages: &[String],
) -> Result<Vec<CaptionTrack>, String> {
    let limit = std::time::Duration::from_secs(20);
    tokio::time::timeout(
        limit,
        crate::innertube::watch::caption_tracks(client, id, languages),
    )
    .await
    .map_err(|_| "The request timed out. Retry.".to_owned())?
    .map_err(crate::innertube::text)
}

/// The text of `track` as WebVTT, which mpv reads.
///
/// # Errors
///
/// A fixed message.
pub async fn text(client: &Client, track: &CaptionTrack) -> Result<String, String> {
    let limit = std::time::Duration::from_secs(20);
    let (data, permit) =
        tokio::time::timeout(limit, timed_text(client, &track.url, track.translated))
            .await
            .map_err(|_| "The request timed out. Retry.".to_owned())??;
    let text = web_vtt(&data, track.auto_generated)?;
    permit.success();
    Ok(text)
}

/// How long a line without a length of its own stays.
const UNTIMED_MS: f64 = 4000.0;

/// YouTube's `json3` captions as WebVTT. Automatic captions roll: each line
/// lasts into the next one, so with `rolling` it ends where the next begins.
fn web_vtt(data: &[u8], rolling: bool) -> Result<String, String> {
    const INVALID: &str = "The received transcript is invalid.";
    let doc: serde_json::Value = serde_json::from_slice(data).map_err(|_| INVALID)?;
    let events = doc["events"].as_array().ok_or(INVALID)?;
    let time = |value: &serde_json::Value| value.as_f64().filter(|ms| ms.is_finite() && *ms >= 0.0);
    let mut lines: Vec<(f64, f64, String)> = events
        .iter()
        .take(20_000)
        .filter_map(|event| {
            let start = time(&event["tStartMs"])?;
            let length = time(&event["dDurationMs"]).unwrap_or(UNTIMED_MS);
            let text: String = event["segs"]
                .as_array()?
                .iter()
                .filter_map(|segment| segment["utf8"].as_str())
                .collect();
            let text = escaped(&text);
            (!text.is_empty()).then_some((start, start + length, text))
        })
        .collect();
    lines.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut vtt = String::from("WEBVTT\n");
    for (index, (start, end, text)) in lines.iter().enumerate() {
        let end = match lines.get(index + 1) {
            Some((next, ..)) if rolling => end.min(*next),
            _ => *end,
        };
        if end > *start {
            vtt.push_str(&format!("\n{} --> {}\n{text}\n", stamp(*start), stamp(end)));
        }
    }
    Ok(vtt)
}

/// A cue's text: without the blank lines that would end it, and with the
/// characters WebVTT reads as markup spelled out.
fn escaped(text: &str) -> String {
    text.lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .collect::<Vec<_>>()
        .join("\n")
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

fn stamp(ms: f64) -> String {
    let ms = ms.round() as u64;
    let (seconds, ms) = (ms / 1000, ms % 1000);
    format!(
        "{:02}:{:02}:{:02}.{ms:03}",
        seconds / 3600,
        seconds / 60 % 60,
        seconds % 60
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn automatic_captions_do_not_stack_and_the_uploaders_keep_their_times() {
        let data = br#"{"events":[
            {"tStartMs":0,"dDurationMs":9000,"id":1,"wWinId":1},
            {"tStartMs":1000,"dDurationMs":4000,"segs":[{"utf8":"hello"},{"utf8":" world"}]},
            {"tStartMs":2990,"dDurationMs":2010,"aAppend":1,"segs":[{"utf8":"\n"}]},
            {"tStartMs":3000,"dDurationMs":3500,"segs":[{"utf8":"next line"}]},
            {"tStartMs":3723004,"segs":[{"utf8":"untimed"}]}
        ]}"#;
        assert_eq!(
            web_vtt(data, true).unwrap(),
            "WEBVTT\n\n00:00:01.000 --> 00:00:03.000\nhello world\n\n00:00:03.000 --> 00:00:06.500\nnext line\n\n01:02:03.004 --> 01:02:07.004\nuntimed\n"
        );
        assert!(
            web_vtt(data, false)
                .unwrap()
                .contains("00:00:01.000 --> 00:00:05.000\nhello world\n")
        );
        assert!(web_vtt(b"<html>blocked</html>", false).is_err());
        assert_eq!(web_vtt(br#"{"events":[]}"#, false).unwrap(), "WEBVTT\n");
    }

    #[test]
    fn a_line_cannot_end_its_cue_or_become_markup() {
        assert_eq!(
            escaped("- <i>Hi</i> & bye\n\n 00:01 --> 00:02 \r\n"),
            "- &lt;i&gt;Hi&lt;/i&gt; &amp; bye\n00:01 --&gt; 00:02"
        );
    }

    #[tokio::test]
    #[ignore = "manual public network check; no account or storage"]
    async fn a_public_video_names_its_captions_and_gives_their_text() {
        let client = Client::default_client().unwrap();
        let tracks = tracks(&client, "aircAruvnKk", &["en".to_owned()])
            .await
            .expect("the tracks");
        let track = tracks.first().expect("a track");
        let text = text(&client, track).await.expect("the text");
        assert!(text.starts_with("WEBVTT\n\n") && text.contains(" --> "));
    }
}
