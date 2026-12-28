//! Player extras: storyboards and caption tracks from `/youtubei/v1/player`.

use serde_json::Value;

use super::super::client::{Client, Error};
use super::super::edit::{Lookup as _, text};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StoryboardSpec {
    pub url_template: String,
    pub frame_width: u32,
    pub frame_height: u32,
    pub frames_per_page_x: u32,
    pub frames_per_page_y: u32,
    pub total_count: u32,
    pub duration_per_frame: u32,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CaptionTrack {
    /// YouTube's name for the track (`.en`, `a.en`), one of a kind in its video.
    pub id: String,
    pub url: String,
    pub lang: String,
    pub lang_name: String,
    pub auto_generated: bool,
    /// YouTube can translate it.
    pub translatable: bool,
    /// This is such a translation.
    pub translated: bool,
}

/// Fetches unauthenticated storyboard and caption metadata from `/youtubei/v1/player`.
pub async fn player_extras(
    rp: &Client,
    id: &str,
) -> Result<(Vec<StoryboardSpec>, Vec<CaptionTrack>), Error> {
    let player = rp.post_player_unauthenticated(id).await?;
    let storyboards = player
        .at("/storyboards/playerStoryboardSpecRenderer/spec")
        .or_else(|| player.at("/storyboards/playerLiveStoryboardSpecRenderer/spec"))
        .and_then(Value::as_str)
        .map(parse_storyboard_spec)
        .unwrap_or_default();
    let captions = parse_caption_tracks(&player);
    Ok((storyboards, captions))
}

/// The app sends this request without the account, so it must not read as a
/// session that ended.
pub(super) const NOT_SHOWN: &str = "the video is not shown without an account";

/// Fetches a video's caption tracks alone, with a translation for each of
/// `languages` that has no track of its own.
///
/// # Errors
///
/// The request's own, and [`Error::Extraction`] when YouTube does not show
/// this video signed out: nothing is known then about its captions.
pub async fn caption_tracks(
    rp: &Client,
    id: &str,
    languages: &[String],
) -> Result<Vec<CaptionTrack>, Error> {
    let player = rp.post_player_unauthenticated(id).await?;
    let mut tracks = parse_caption_tracks(&player);
    if tracks.is_empty()
        && player
            .at("/playabilityStatus/status")
            .and_then(Value::as_str)
            .is_some_and(|status| status != "OK")
    {
        return Err(Error::Extraction(NOT_SHOWN.into()));
    }
    let translations = parse_translations(&player, &tracks, languages);
    tracks.extend(translations);
    Ok(tracks)
}

/// The translations to offer: for each of `languages` without a track, from
/// the uploader's own captions rather than the automatic ones.
pub(super) fn parse_translations(
    player: &Value,
    tracks: &[CaptionTrack],
    languages: &[String],
) -> Vec<CaptionTrack> {
    let Some(source) = tracks
        .iter()
        .filter(|track| track.translatable)
        .min_by_key(|track| track.auto_generated)
    else {
        return Vec::new();
    };
    let base = |code: &str| code.split('-').next().unwrap_or(code).to_ascii_lowercase();
    let offered = player
        .at("/captions/playerCaptionsTracklistRenderer/translationLanguages")
        .and_then(Value::as_array)
        .map(Vec::as_slice)
        .unwrap_or_default();
    languages
        .iter()
        .filter(|language| !tracks.iter().any(|track| base(&track.lang) == **language))
        .filter_map(|language| {
            let (code, name) = offered.iter().find_map(|offer| {
                let code = offer.get("languageCode")?.as_str()?;
                (base(code) == *language).then(|| {
                    (
                        code,
                        text(offer.get("languageName")).unwrap_or_else(|| code.to_owned()),
                    )
                })
            })?;
            Some(CaptionTrack {
                id: format!("{}>{code}", source.id),
                url: format!("{}&tlang={code}", source.url),
                lang: code.to_owned(),
                lang_name: format!("{name} from {}", source.lang_name),
                auto_generated: source.auto_generated,
                translatable: false,
                translated: true,
            })
        })
        .collect()
}

pub fn parse_storyboard_spec(spec: &str) -> Vec<StoryboardSpec> {
    let mut parts = spec.split('|');
    let Some(base_url) = parts.next() else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for (level, entry) in parts.enumerate() {
        let fields: Vec<&str> = entry.split('#').collect();
        if fields.len() < 8 {
            continue;
        }
        let Ok(frame_width) = fields[0].parse::<u32>() else {
            continue;
        };
        let Ok(frame_height) = fields[1].parse::<u32>() else {
            continue;
        };
        let Ok(total_count) = fields[2].parse::<u32>() else {
            continue;
        };
        let Ok(frames_per_page_x) = fields[3].parse::<u32>() else {
            continue;
        };
        let Ok(frames_per_page_y) = fields[4].parse::<u32>() else {
            continue;
        };
        let Ok(duration_per_frame) = fields[5].parse::<u32>() else {
            continue;
        };
        let name = fields[6];
        let sigh = fields[7];
        let sep = if base_url.contains('?') { '&' } else { '?' };
        let url_template = format!(
            "{}{sep}sigh={sigh}",
            base_url
                .replace("$L", &level.to_string())
                .replace("$N", name)
        );
        out.push(StoryboardSpec {
            url_template,
            frame_width,
            frame_height,
            frames_per_page_x,
            frames_per_page_y,
            total_count,
            duration_per_frame,
        });
    }
    out
}

pub(super) fn parse_caption_tracks(player: &Value) -> Vec<CaptionTrack> {
    let Some(tracks) = player
        .at("/captions/playerCaptionsTracklistRenderer/captionTracks")
        .and_then(Value::as_array)
    else {
        return Vec::new();
    };
    tracks
        .iter()
        .filter_map(|track| {
            let url = track.get("baseUrl")?.as_str()?.to_owned();
            let lang = track.get("languageCode")?.as_str()?.to_owned();
            let lang_name = text(track.get("name")).unwrap_or_else(|| lang.clone());
            let auto_generated = track.get("kind").and_then(Value::as_str) == Some("asr");
            // Two tracks can share a language; without a name of its own
            // one is told apart by its kind.
            let id = track.get("vssId").and_then(Value::as_str).map_or_else(
                || format!("{}.{lang}", if auto_generated { "a" } else { "" }),
                str::to_owned,
            );
            let translatable = track
                .get("isTranslatable")
                .and_then(Value::as_bool)
                .unwrap_or(false);
            Some(CaptionTrack {
                id,
                url,
                lang,
                lang_name,
                auto_generated,
                translatable,
                translated: false,
            })
        })
        .collect()
}
