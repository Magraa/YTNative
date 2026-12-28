//! The Shorts that follow one another.

use serde_json::json;
use ytnative_youtube::innertube::shorts::{parse_next_shorts, sequence_params};

#[test]
fn the_next_shorts_are_read_in_order_without_advertisements() {
    let entry = |endpoint| json!({ "command": { "reelWatchEndpoint": endpoint } });
    let page = json!({ "entries": [
        entry(json!({ "videoId": "aaaaaaaaaaa" })),
        entry(json!({ "videoId": "bbbbbbbbbbb", "unserializedPrefetchData": {
            "playerResponse": { "videoDetails": {
                "videoId": "bbbbbbbbbbb",
                "title": "A short",
                "author": "A channel",
                "channelId": "UCxxxxxxxxxxxxxxxxxxxxxx",
                "viewCount": "1234"
            } }
        } })),
        entry(json!({ "videoId": "ccccccccccc", "adClientParams": { "isAd": true } })),
        entry(json!({ "videoId": "not an id" })),
        entry(json!({ "videoId": "ddddddddddd" })),
        { "command": {} },
    ] });
    let shorts = parse_next_shorts(&page, "aaaaaaaaaaa");
    let ids: Vec<&str> = shorts.iter().map(|video| video.id.as_str()).collect();
    assert_eq!(ids, ["bbbbbbbbbbb", "ddddddddddd"]);
    assert!(shorts.iter().all(|video| video.short));
    assert_eq!(shorts[0].title, "A short");
    assert_eq!(shorts[0].channel.as_deref(), Some("A channel"));
    assert_eq!(shorts[0].views, Some(1234));
    assert!(shorts[1].title.is_empty() && shorts[1].channel.is_none());
    assert!(parse_next_shorts(&json!({}), "aaaaaaaaaaa").is_empty());
}

#[test]
fn a_sequence_continues_from_the_short_it_names() {
    // Field 1 is the id, field 5 the kind of sequence youtube.com asks for.
    assert_eq!(sequence_params("aaaaaaaaaaa"), "CgthYWFhYWFhYWFhYSoCGAY=");
}
