use crate::{CommentsKey, Context, Event};
use std::sync::Arc;
use std::time::Duration;
use ytnative_core::download::DownloadError;
use ytnative_youtube::backoff::RequestIntent;
use ytnative_youtube::captions::{self, CaptionTrack};
use ytnative_youtube::{innertube, resolve, ytdlp::YtdlLoaded};

/// The longest an answer is held until YouTube serves its streams, which is
/// a few seconds after the lookup at most.
const MAX_HOLD: Duration = Duration::from_secs(12);

pub(super) async fn playlist_more(
    context: &Context,
    generation: u64,
    id: String,
    more: innertube::More,
) {
    let result = innertube::more_videos(&context.rp, &more).await;
    context.send(Event::PlayingPlaylist {
        generation,
        id,
        result,
    });
}

pub(super) async fn details(context: &Context, generation: u64, id: String, allow_probe: bool) {
    let rp = if allow_probe {
        context.rp.for_user_request()
    } else {
        context.rp.clone()
    };
    let result = innertube::details(&rp, &id).await;
    if let Err(error) = &result {
        log::warn!("loading the details of {id} failed: {error}");
    }
    context.send(Event::Details {
        generation,
        result: Box::new(result),
    });
}

pub(super) async fn extras(context: &Context, generation: u64, id: String, language: String) {
    let result = ytnative_youtube::extras::load(&context.rp, &id, &language).await;
    context.send(Event::Extras { generation, result });
}

pub(super) async fn caption_tracks(context: &Context, id: String, languages: Vec<String>) {
    let result = captions::tracks(&context.rp, &id, &languages).await;
    if let Err(error) = &result {
        log::warn!("loading the captions' list of {id} failed: {error}");
    }
    context.send(Event::CaptionTracks { id, result });
}

pub(super) async fn captions(context: &Context, id: String, track: CaptionTrack) {
    let result = captions::text(&context.rp, &track).await.map(Arc::from);
    if let Err(error) = &result {
        log::warn!("loading captions of {id} failed: {error}");
    }
    context.send(Event::Captions {
        id,
        track: track.id,
        result,
    });
}

pub(super) async fn comments(
    context: &Context,
    generation: u64,
    key: CommentsKey,
    video_id: String,
    token: String,
    allow_probe: bool,
    visitor_data: Option<String>,
) {
    let rp = if allow_probe {
        context.rp.for_user_request()
    } else {
        context.rp.clone()
    };
    let result = innertube::comments(&rp, &token, visitor_data.as_deref(), &video_id).await;
    if let Err(error) = &result {
        log::warn!("loading comments failed: {error}");
    }
    context.send(Event::Comments {
        generation,
        key,
        token,
        result,
    });
}

pub(super) async fn segments(context: &Context, id: String) {
    let lookup = id.clone();
    match tokio::task::spawn_blocking(move || ytnative_youtube::sponsorblock::segments(&lookup))
        .await
    {
        Ok(Ok(segments)) => context.send(Event::Segments { id, segments }),
        Ok(Err(error)) => log::warn!("{error}"),
        Err(error) => log::warn!("the SponsorBlock lookup stopped: {error}"),
    }
}

/// Looks a video's streams up before it is opened, once more when YouTube
/// refuses the ones it named.
pub(super) async fn look_up_streams(context: &Context, id: String, resolution: u32) {
    let mut result = look_up_once(context, &id, resolution).await;
    if refused(&result).await {
        log::debug!("the streams looked up were refused");
        result = look_up_once(context, &id, resolution).await;
        if refused(&result).await {
            result = Err(DownloadError::Other);
        }
    }
    context.send(Event::StreamsFound {
        id,
        result: result.map(Box::new),
    });
}

/// The play that asked holds the permit, so its outcome decides whether
/// requests to YouTube are paused. A bot check can also mean that the session
/// has ended, and yt-dlp does not tell the two apart.
pub(super) async fn look_up_signed_in(context: &Context, id: String, resolution: u32) {
    let result = resolve::look_up_signed_in(&context.rp, &id, resolution).await;
    match &result {
        Ok(loaded) => tokio::time::sleep(hold(loaded, ytnative_core::util::now())).await,
        Err(error) => {
            log::warn!("the signed-in lookup failed: {error}");
            if *error == DownloadError::BotCheck && context.rp.session_ended().await {
                // It ends the wait for the video too, and offers to sign in.
                context.send(Event::SessionExpired(
                    "Your YouTube session has expired.".to_owned(),
                ));
                return;
            }
        }
    }
    context.send(Event::SignedInStreams {
        id,
        result: result.map(Box::new),
    });
}

/// It is background work: nothing goes out while requests to YouTube are
/// paused, and a limit met here pauses them all.
async fn look_up_once(
    context: &Context,
    id: &str,
    resolution: u32,
) -> Result<YtdlLoaded, DownloadError> {
    let permit = context
        .rp
        .gate()
        .begin(RequestIntent::Background)
        .map_err(|_| DownloadError::RateLimited)?;
    let result = resolve::look_up(id, resolution).await;
    match &result {
        Ok(_) => permit.success(),
        Err(DownloadError::RateLimited) => permit.limited(None),
        Err(_) => drop(permit),
    }
    if let Ok(loaded) = &result {
        tokio::time::sleep(hold(loaded, ytnative_core::util::now())).await;
    }
    result
}

async fn refused(result: &Result<YtdlLoaded, DownloadError>) -> bool {
    let Ok(YtdlLoaded {
        streams: Some(streams),
        ..
    }) = result
    else {
        return false;
    };
    let streams = streams.clone();
    tokio::task::spawn_blocking(move || resolve::refused(&streams))
        .await
        .unwrap_or(false)
}

/// How long until YouTube serves the streams looked up.
fn hold(loaded: &YtdlLoaded, now: i64) -> Duration {
    let wait = loaded.available_at.unwrap_or(now).saturating_sub(now);
    Duration::from_secs(u64::try_from(wait).unwrap_or(0)).min(MAX_HOLD)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_answer_is_held_until_its_streams_are_served() {
        let at = |available_at| YtdlLoaded {
            available_at,
            ..YtdlLoaded::default()
        };
        assert_eq!(hold(&at(None), 100), Duration::ZERO);
        assert_eq!(hold(&at(Some(95)), 100), Duration::ZERO);
        assert_eq!(hold(&at(Some(104)), 100), Duration::from_secs(4));
        assert_eq!(hold(&at(Some(9_000)), 100), MAX_HOLD);
    }
}
