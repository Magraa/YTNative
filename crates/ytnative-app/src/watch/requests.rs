//! Admitted playback requests: their probe deadline, how a load ends, and
//! what the watch page says when a video could not play.

use super::{App, DirectFallback, Duration, Instant, Mpv, mpv};
use ytnative_youtube::backoff::{RequestIntent, RequestPermit};

pub(super) const PLAYBACK_PROBE_TIMEOUT: Duration = Duration::from_secs(45);

pub(crate) struct PlaybackRequest {
    pub(super) load: mpv::LoadId,
    permit: RequestPermit,
    pub(super) deadline: Option<Instant>,
    pub(super) enable_captions: bool,
    pub(crate) bot_check_fallback: bool,
    /// The complete lookup is making up for a quick one that failed.
    pub(super) after_quick: bool,
}

impl PlaybackRequest {
    pub(crate) fn new(
        load: mpv::LoadId,
        permit: RequestPermit,
        now: Instant,
        ctx: &egui::Context,
    ) -> Self {
        let deadline = permit.is_probe().then(|| {
            ctx.request_repaint_after(PLAYBACK_PROBE_TIMEOUT);
            now + PLAYBACK_PROBE_TIMEOUT
        });
        Self {
            load,
            permit,
            deadline,
            enable_captions: false,
            bot_check_fallback: false,
            after_quick: false,
        }
    }

    pub(super) fn cancel_if_expired(
        request: &mut Option<Self>,
        player: &mut Mpv,
        now: Instant,
    ) -> bool {
        let expired = request.as_ref().is_some_and(|request| {
            request.load == player.load_id()
                && request.deadline.is_some_and(|deadline| deadline <= now)
        });
        if expired {
            if let Err(error) = player.stop() {
                log::warn!("mpv: {error}");
            }
            *request = None;
        }
        expired
    }

    /// Hands the admission on to another way of opening the same video.
    pub(super) fn into_permit(self) -> RequestPermit {
        self.permit
    }

    /// Drops any pending bot-check recovery confirmation without cancelling
    /// the active load itself (used when the account or browser session changes).
    pub(super) fn invalidate_bot_check_fallback(&mut self) {
        self.bot_check_fallback = false;
    }

    /// Marks the admitted request successful when `load` matches and returns
    /// whether this load recovered from a signed-out bot check.
    pub(super) fn loaded(&mut self, load: mpv::LoadId) -> bool {
        if self.load != load {
            return false;
        }
        self.permit.mark_success();
        self.deadline = None;
        std::mem::take(&mut self.bot_check_fallback)
    }
    pub(super) fn failed(self, failure: mpv::Failure) -> RequestIntent {
        let intent = self.permit.intent();
        if playback_was_limited(failure) {
            self.permit.limited(None);
        } else if failure == mpv::Failure::AgeRestricted {
            self.permit.success();
        }
        intent
    }
}

impl App {
    pub(crate) fn reload_playback(&mut self, enable_captions: bool) {
        let with_account = self.plays_with_account(self.state.watching_live());
        let (Some(player), Some(video)) = (&mut self.player, &self.state.watching) else {
            return;
        };
        let status = player.status();
        if status.idle {
            return;
        }
        let (position, paused) = (status.position, status.paused);
        let permit = match self.backend.begin_playback(enable_captions) {
            Ok(permit) => permit,
            Err(message) => {
                if enable_captions {
                    self.show_osd(message.to_owned());
                }
                return;
            }
        };
        self.active_streams = None;
        self.direct_fallback = None;
        if with_account {
            self.wait_for_account(permit, mpv::Failure::BotCheck, Some(position), paused);
            return;
        }
        // Only the complete lookup has captions that could not be fetched
        // beside the video.
        let complete = enable_captions
            || (self.state.settings.captions.is_some() && self.state.captions.unavailable());
        let quick = self.quick_lookup.args(video.live).filter(|_| !complete);
        player.set_quick_lookup(quick);
        self.playback_request = match player.reload(&video.url(), position, paused) {
            Ok(()) => {
                self.direct_fallback = DirectFallback::after_quick(player, Some(position), paused);
                let mut request = PlaybackRequest::new(
                    player.load_id(),
                    permit,
                    Instant::now(),
                    self.backend.context(),
                );
                request.enable_captions = enable_captions;
                Some(request)
            }
            Err(error) => {
                log::warn!("mpv: {error}");
                if enable_captions {
                    self.show_osd(error.to_string());
                }
                None
            }
        };
    }
}

pub(super) fn playback_was_limited(failure: mpv::Failure) -> bool {
    matches!(failure, mpv::Failure::BotCheck | mpv::Failure::RateLimited)
}

/// What the watch page says when a video could not play, taking into account
/// whether the failed load already used the browser session.
pub(super) fn failure_message_for_load(failure: mpv::Failure, signed_in: bool) -> &'static str {
    if failure == mpv::Failure::BotCheck && signed_in {
        return "YouTube asked to confirm you are not a bot even though you are signed in. Check that youtube.com works in your browser, or try again later.";
    }
    failure_message(failure)
}

/// What the watch page says when a video could not play.
pub fn failure_message(failure: mpv::Failure) -> &'static str {
    match failure {
        mpv::Failure::BotCheck => {
            "YouTube asked to confirm you are not a bot for this connection. Sign in to your account or try again later."
        }
        mpv::Failure::AgeRestricted => "This video is age-restricted and needs signing in.",
        mpv::Failure::Unavailable => "This video is private or unavailable.",
        mpv::Failure::Forbidden => {
            "YouTube refused access to the stream (HTTP 403). The stream link may have expired or access may be restricted. Try reopening the video."
        }
        mpv::Failure::RateLimited => {
            "YouTube is limiting requests (HTTP 429). Wait a while before trying again."
        }
        mpv::Failure::Extraction => {
            "yt-dlp could not extract the stream signature. Try updating yt-dlp and reopening the video."
        }
        mpv::Failure::YtdlMissing => {
            "YTNative could not start yt-dlp, which it needs to play videos. Install yt-dlp and Deno, then restart YTNative (sign out and back in first if you just installed them)."
        }
        mpv::Failure::YtdlFailed => {
            "yt-dlp could not get this video's streams. Update yt-dlp, make sure Deno is installed, and try reopening the video."
        }
        mpv::Failure::Loading => {
            "mpv could not open the video stream. Check your connection and try reopening the video."
        }
        mpv::Failure::Interrupted => {
            "Playback was interrupted after the video loaded. The player did not identify the cause; the connection or stream link may no longer be valid. Try reopening the video."
        }
        mpv::Failure::AudioOutput => {
            "mpv could not initialize audio output. Check your audio device and try again."
        }
        mpv::Failure::VideoOutput => {
            "mpv could not initialize video output. Try restarting the app."
        }
        mpv::Failure::UnknownFormat => "mpv could not recognize the stream format.",
        mpv::Failure::Other => {
            "Could not play this video. The player did not identify the cause. Try reopening the video."
        }
    }
}
