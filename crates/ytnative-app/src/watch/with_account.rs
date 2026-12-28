//! Playing with the signed-in account a video YouTube refused signed out.
//!
//! mpv's yt-dlp can read a session only from a browser. An account that came
//! from a sign-in window or a cookies.txt file has none to read, so the
//! backend looks the video up with the session it holds and mpv opens the
//! streams. YouTube serves those without the session.

use super::requests::failure_message_for_load;
use super::{App, AwaitedStreams, Command, DirectFallback, Instant, PlaybackRequest, mpv, ytdlp};
use ytnative_core::download::DownloadError;
use ytnative_youtube::backoff::RequestPermit;

/// Whether an account can help after this failure.
pub(super) fn account_can_help(failure: mpv::Failure) -> bool {
    matches!(
        failure,
        mpv::Failure::BotCheck | mpv::Failure::AgeRestricted | mpv::Failure::Unavailable
    )
}

/// What to say when the account's lookup failed too, after the signed-out
/// load failed with `refused`.
fn account_failure(error: DownloadError, refused: mpv::Failure) -> &'static str {
    let failure = match error {
        DownloadError::BotCheck => mpv::Failure::BotCheck,
        DownloadError::RateLimited => mpv::Failure::RateLimited,
        DownloadError::YtdlpMissing => mpv::Failure::YtdlMissing,
        DownloadError::Interrupted => return "The request timed out. Retry.",
        // The account may not see the video either.
        _ => refused,
    };
    failure_message_for_load(failure, true)
}

impl App {
    /// Whether the app is signed in with a session that mpv cannot use. A
    /// live stream plays only through mpv's own lookup.
    pub(super) fn has_account_lookup(&self, live: bool) -> bool {
        !live && self.state.signed_in() && self.playback_browser.is_none()
    }

    /// Whether a video goes straight to the account's lookup: one lately
    /// needed it, and asking signed out first would only fail again.
    pub(crate) fn plays_with_account(&self, live: bool) -> bool {
        self.has_account_lookup(live) && self.bot_check.needs_session(Instant::now())
    }

    /// Leaves the player idle and asks for the streams of the video being
    /// watched with the account.
    pub(super) fn wait_for_account(
        &mut self,
        permit: RequestPermit,
        refused: mpv::Failure,
        start: Option<f64>,
        paused: bool,
    ) {
        let (Some(player), Some(video)) = (&mut self.player, &self.state.watching) else {
            return;
        };
        self.active_streams = None;
        self.direct_fallback = None;
        self.playback_request = None;
        let ctx = self.backend.context();
        match AwaitedStreams::wait(player, &video.id, permit, start, paused, ctx) {
            Ok(awaited) => {
                self.awaited_streams = Some(awaited.wait_for_account(refused, ctx));
                self.state.player_error = None;
                self.backend.send(Command::LookUpSignedIn {
                    id: video.id.clone(),
                    resolution: self.state.settings.quality.limit(),
                });
            }
            Err(error) => self.state.player_error = Some(error.to_string()),
        }
    }

    /// Opens the video waiting for its account lookup, or says why not.
    pub(crate) fn account_streams_found(
        &mut self,
        id: &str,
        result: Result<Box<ytdlp::YtdlLoaded>, DownloadError>,
    ) {
        let Some(awaited) = self
            .awaited_streams
            .take_if(|awaited| awaited.id == id && awaited.for_account())
        else {
            return;
        };
        let (permit, start, refused) = awaited.into_parts();
        let refused = refused.unwrap_or(mpv::Failure::BotCheck);
        let Some(player) = &mut self.player else {
            return;
        };
        let found = result.and_then(|loaded| {
            let streams = loaded.streams.clone().ok_or(DownloadError::Other)?;
            Ok((streams, loaded))
        });
        let (mut streams, loaded) = match found {
            Ok(found) => found,
            Err(error) => {
                if matches!(error, DownloadError::BotCheck | DownloadError::RateLimited) {
                    self.bot_check.clear_window();
                    permit.limited(None);
                }
                self.playback_report.cancel();
                self.state.player_error = Some(account_failure(error, refused).into());
                return;
            }
        };
        if self.state.audio_only
            && let Some(audio) = streams.audio_url.take()
        {
            streams.primary_url = audio;
        }
        // Paused or resumed since: what the player says now holds.
        let paused = player.status().paused;
        match DirectFallback::open(player, &streams, start, paused) {
            Ok(_) => {
                let mut request = PlaybackRequest::new(
                    player.load_id(),
                    permit,
                    Instant::now(),
                    self.backend.context(),
                );
                request.bot_check_fallback = refused == mpv::Failure::BotCheck;
                self.playback_request = Some(request);
                self.show_looked_up(*loaded);
            }
            Err(error) => self.state.player_error = Some(error.to_string()),
        }
    }

    /// The account being waited for is gone.
    pub(crate) fn forget_account_lookup(&mut self) {
        if self
            .awaited_streams
            .take_if(|awaited| awaited.for_account())
            .is_some()
        {
            self.state.player_error =
                Some(failure_message_for_load(mpv::Failure::BotCheck, false).into());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_account_is_tried_only_where_signing_in_can_help() {
        for (failure, helps) in [
            (mpv::Failure::BotCheck, true),
            (mpv::Failure::AgeRestricted, true),
            (mpv::Failure::Unavailable, true),
            (mpv::Failure::RateLimited, false),
            (mpv::Failure::Forbidden, false),
            (mpv::Failure::Loading, false),
        ] {
            assert_eq!(account_can_help(failure), helps, "{failure:?}");
        }
    }

    #[test]
    fn a_failed_account_lookup_never_asks_to_sign_in() {
        let refused = mpv::Failure::BotCheck;
        for error in [
            DownloadError::BotCheck,
            DownloadError::Other,
            DownloadError::Unavailable,
        ] {
            let message = account_failure(error, refused);
            assert!(
                message.contains("even though you are signed in"),
                "{message}"
            );
        }
        assert_eq!(
            account_failure(DownloadError::Unavailable, mpv::Failure::Unavailable),
            super::super::failure_message(mpv::Failure::Unavailable)
        );
        assert_eq!(
            account_failure(DownloadError::Interrupted, refused),
            "The request timed out. Retry."
        );
    }
}
