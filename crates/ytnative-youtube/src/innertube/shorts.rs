//! The Shorts YouTube plays one after another.

use serde_json::{Value, json};

use super::client::{Client, base64_encode, proto_bytes, proto_varint};
use super::edit::Lookup as _;
use ytnative_core::{links, model::Video};

/// Fetches the Shorts YouTube would play after the Short `id`, signed out.
/// They have no title until YouTube includes one: the watch page's details
/// fill it in.
pub async fn next_shorts(rp: &Client, id: &str) -> Result<Vec<Video>, String> {
    let page = rp
        .post_raw(
            "reel/reel_watch_sequence",
            &json!({ "sequenceParams": sequence_params(id) }),
            false,
            None,
        )
        .await
        .map_err(super::text)?;
    Ok(parse_next_shorts(&page, id))
}

/// The request's protobuf: the Short to continue from, and the kind of
/// sequence youtube.com asks for.
pub fn sequence_params(id: &str) -> String {
    let mut kind = Vec::new();
    proto_varint(3, 6, &mut kind);
    let mut params = Vec::new();
    proto_bytes(1, id.as_bytes(), &mut params);
    proto_bytes(5, &kind, &mut params);
    base64_encode(&params)
}

/// The Shorts of a sequence in order, without advertisements and `after`.
pub fn parse_next_shorts(page: &Value, after: &str) -> Vec<Video> {
    let Some(entries) = page.get("entries").and_then(Value::as_array) else {
        return Vec::new();
    };
    entries
        .iter()
        .filter_map(|entry| entry.at("/command/reelWatchEndpoint"))
        .filter(|endpoint| endpoint.get("adClientParams").is_none())
        .filter_map(|endpoint| {
            let id = endpoint.get("videoId").and_then(Value::as_str)?;
            if id == after || !links::is_video_id(id) {
                return None;
            }
            let mut video = Video::from_id(id.to_owned());
            video.short = true;
            if let Some(details) =
                endpoint.at("/unserializedPrefetchData/playerResponse/videoDetails")
            {
                let text = |key: &str| {
                    details
                        .get(key)
                        .and_then(Value::as_str)
                        .filter(|value| !value.is_empty())
                        .map(str::to_owned)
                };
                video.title = text("title").unwrap_or_default();
                video.channel = text("author");
                video.channel_id = text("channelId");
                video.views = text("viewCount").and_then(|views| views.parse().ok());
            }
            Some(video)
        })
        .collect()
}
