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

/// What to say when YouTube asked for a bot check signed out, and the
/// account's lookup failed for a reason of its own.
const FAILED_WITH_ACCOUNT: &str = "YouTube asked to confirm you are not a bot, and the video could not be looked up with your account either. Try again later.";

/// What to say when the account's lookup failed too, after the signed-out
/// load failed with `refused`. It blames the account's session only when the
/// lookup did.
fn account_failure(error: DownloadError, refused: mpv::Failure) -> &'static str {
    let failure = match error {
        DownloadError::BotCheck => mpv::Failure::BotCheck,
        DownloadError::RateLimited => mpv::Failure::RateLimited,
        DownloadError::YtdlpMissing => mpv::Failure::YtdlMissing,
        DownloadError::Extraction => mpv::Failure::Extraction,
        DownloadError::Unavailable => mpv::Failure::Unavailable,
        DownloadError::Interrupted => return "The request timed out. Retry.",
        DownloadError::SignInIncomplete => return error.message(),
        _ if refused == mpv::Failure::BotCheck => return FAILED_WITH_ACCOUNT,
        // The account may not see the video either.
        _ => refused,
    };
    failure_message_for_load(failure, true)
}

/// Whether requests to YouTube pause after the account's lookup failed. The
/// bot check met signed out still stands when the account got no answer:
/// without a pause, each Retry would send both lookups again.
fn pauses_requests(error: DownloadError, refused: mpv::Failure) -> bool {
    match error {
        DownloadError::BotCheck | DownloadError::RateLimited => true,
        DownloadError::Extraction
        | DownloadError::Forbidden
        | DownloadError::Interrupted
        | DownloadError::Other => refused == mpv::Failure::BotCheck,
        // YouTube answered the account, or was not asked. A pause would also
        // refuse the new sign-in that an incomplete one needs.
        _ => false,
    }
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
                if pauses_requests(error, refused) {
                    self.bot_check.clear_window();
                    permit.limited(None);
                } else if error == DownloadError::SignInIncomplete {
                    self.bot_check.clear_window();
                    self.state.sign_in_is_incomplete();
                }
                self.playback_report.cancel();
                self.state.player_error = Some(account_failure(error, refused).into());
                return;
            }
        };
        if self.state.audio_only {
            streams = streams.sound_only();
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
    use super::super::State;
    use super::*;
    use crate::AccountState;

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
        let signed_out = super::super::failure_message(refused);
        for error in DownloadError::ALL {
            assert_ne!(account_failure(error, refused), signed_out, "{error:?}");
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

    #[test]
    fn a_bot_check_is_blamed_on_the_account_only_when_it_met_one() {
        let refused = mpv::Failure::BotCheck;
        for error in DownloadError::ALL {
            assert_eq!(
                account_failure(error, refused).contains("even though you are signed in"),
                error == DownloadError::BotCheck,
                "{error:?}"
            );
        }
        assert_eq!(
            account_failure(DownloadError::Network, refused),
            FAILED_WITH_ACCOUNT
        );
        // Not a bot check: what YouTube said signed out still holds.
        assert_eq!(
            account_failure(DownloadError::SignInRequired, mpv::Failure::AgeRestricted),
            super::super::failure_message(mpv::Failure::AgeRestricted)
        );
    }

    #[test]
    fn requests_pause_unless_the_account_got_an_answer() {
        let refused = mpv::Failure::BotCheck;
        for error in [
            DownloadError::BotCheck,
            DownloadError::RateLimited,
            DownloadError::Extraction,
            DownloadError::Interrupted,
            DownloadError::Other,
        ] {
            assert!(pauses_requests(error, refused), "{error:?}");
        }
        for error in [
            DownloadError::Unavailable,
            DownloadError::SignInIncomplete,
            DownloadError::Network,
            DownloadError::YtdlpMissing,
        ] {
            assert!(!pauses_requests(error, refused), "{error:?}");
        }
        // Signed out, YouTube had answered: nothing limits the address.
        assert!(!pauses_requests(
            DownloadError::Other,
            mpv::Failure::AgeRestricted
        ));
        assert!(pauses_requests(
            DownloadError::BotCheck,
            mpv::Failure::AgeRestricted
        ));
    }

    #[test]
    fn an_incomplete_sign_in_offers_to_sign_in_again_and_keeps_the_account() {
        let mut state = State {
            account: AccountState::SignedIn(7),
            ..Default::default()
        };
        let say = |error| Some(account_failure(error, mpv::Failure::BotCheck).to_owned());
        state.player_error = say(DownloadError::BotCheck);
        assert!(!state.sign_in_could_help());
        state.player_error = say(DownloadError::SignInIncomplete);
        assert!(state.sign_in_could_help());
        state.sign_in_is_incomplete();
        assert_eq!(state.expired_account, Some(7));
        assert_eq!(state.account, AccountState::SignedIn(7));
    }
}
