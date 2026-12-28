//! Second attempts at a refused play: streams already looked up, and the
//! quick lookup, fall back once to yt-dlp's complete one, and a video
//! YouTube refuses signed out retries with the browser's session.

use super::{App, Duration, HashSet, Instant, Mpv, PlaybackRequest, mpv, ytdlp};
use ytnative_youtube::backoff::{RequestIntent, RequestPermit};

/// How long playback keeps using the configured browser session after a
/// signed-out bot check is resolved by that session. Once expired, the next
/// video probes signed out again.
pub(crate) const BOT_CHECK_SESSION_WINDOW: Duration = Duration::from_secs(30 * 60);

/// How an admitted playback load should authenticate with yt-dlp.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum PlaybackSession {
    /// Extract signed out (the default for all playback).
    Anonymous,
    /// Extract with the configured browser session while an earlier signed-out
    /// bot check on this connection is within [`BOT_CHECK_SESSION_WINDOW`].
    BrowserWindow,
    /// One-shot user-initiated retry of a video that previously hit a bot check.
    BrowserBotCheckRetry,
}

impl PlaybackSession {
    pub(crate) fn uses_browser_session(self) -> bool {
        !matches!(self, Self::Anonymous)
    }

    pub(crate) fn confirms_bot_check_recovery(self) -> bool {
        matches!(self, Self::BrowserBotCheckRetry)
    }
}

/// In-memory tracking of signed-out playback bot checks for the active account.
///
/// Cleared whenever the browser session is removed or changed (sign-out or
/// account switch) and never persisted to disk.
#[derive(Default)]
pub(crate) struct BotCheckRecovery {
    checked_videos: HashSet<String>,
    signed_in_until: Option<Instant>,
}

impl BotCheckRecovery {
    pub(crate) fn record_bot_check(&mut self, video_id: String) {
        self.checked_videos.insert(video_id);
    }

    pub(crate) fn mark_signed_in_required(&mut self, now: Instant) {
        self.signed_in_until = Some(now + BOT_CHECK_SESSION_WINDOW);
    }

    pub(crate) fn clear_window(&mut self) {
        self.signed_in_until = None;
    }

    /// Whether playback goes through the browser's session for now.
    pub(super) fn needs_session(&self, now: Instant) -> bool {
        self.signed_in_until.is_some_and(|until| now < until)
    }

    pub(crate) fn clear_all(&mut self) {
        self.checked_videos.clear();
        self.signed_in_until = None;
    }

    /// Chooses whether an admitted load should use the configured browser
    /// session. Always returns [`PlaybackSession::Anonymous`] when no browser
    /// session is configured (signed-out or `cookies.txt` usage).
    pub(crate) fn select_session(
        &mut self,
        video: &str,
        permit: &RequestPermit,
        player: &Mpv,
        now: Instant,
    ) -> PlaybackSession {
        if !player.has_browser_session() {
            return PlaybackSession::Anonymous;
        }
        if let Some(until) = self.signed_in_until {
            if now < until {
                self.checked_videos.remove(video);
                return PlaybackSession::BrowserWindow;
            }
            self.signed_in_until = None;
        }
        if permit.intent() == RequestIntent::UserInitiated && self.checked_videos.remove(video) {
            return PlaybackSession::BrowserBotCheckRetry;
        }
        PlaybackSession::Anonymous
    }
}

/// Starts a manual playback retry with the explicitly selected `session`,
/// instead of letting `Mpv::reload` carry forward a stale `signed_in` flag
/// after `clear_window()` or window expiry.
pub(crate) fn load_retry_playback(
    player: &mut Mpv,
    url: &str,
    start: Option<f64>,
    session: PlaybackSession,
) -> Result<(), mpv::Error> {
    player.load_with_browser_session(url, start, session.uses_browser_session())
}

/// Retries a signed-out playback load that hit YouTube's bot check using the
/// configured browser session, keeping the original request permit and probe
/// deadline so the shared circuit is only paused if the retry also fails.
pub(super) fn retry_bot_check_signed_in(player: &mut Mpv, request: &mut PlaybackRequest) -> bool {
    let paused = player.status().paused;
    let retried = player.retry_signed_in().unwrap_or_else(|error| {
        log::warn!("mpv: {error}");
        false
    });
    if retried {
        if paused && let Err(error) = player.set_paused(true) {
            log::warn!("mpv: {error}");
        }
        request.load = player.load_id();
        request.bot_check_fallback = true;
    }
    retried
}

/// How a load that can still fall back got its streams.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Shortcut {
    /// They were looked up earlier.
    Known,
    /// yt-dlp's quick lookup.
    Quick,
}

/// Parameters kept while a load that skipped yt-dlp's complete lookup is
/// opening, so it can fall back: stale or refused streams to a quick lookup,
/// once, and a quick lookup that did not help to the complete one.
pub(crate) struct DirectFallback {
    pub(super) load: mpv::LoadId,
    pub(super) start: Option<f64>,
    pub(super) paused: bool,
    pub(super) shortcut: Shortcut,
    /// The video was already looked up again.
    pub(super) again: bool,
}

impl DirectFallback {
    /// Opens streams that were already looked up.
    pub(super) fn open(
        player: &mut Mpv,
        streams: &ytdlp::StreamUrls,
        start: Option<f64>,
        paused: bool,
    ) -> Result<Self, mpv::Error> {
        player.load_direct(&mpv::DirectLoad {
            primary_url: &streams.primary_url,
            audio_url: streams.audio_url.as_deref(),
            user_agent: streams.user_agent.as_deref(),
            sub_files: &[],
            request_size: streams.request_size,
            start,
            paused,
        })?;
        Ok(Self {
            load: player.load_id(),
            start,
            paused,
            shortcut: Shortcut::Known,
            again: false,
        })
    }

    /// Opens `url` through mpv's ytdl hook, with the lookup the player is
    /// set to. Nothing is left to fall back on after a complete one.
    pub(super) fn look_up(
        player: &mut Mpv,
        url: &str,
        start: Option<f64>,
        paused: bool,
        signed_in: bool,
    ) -> Result<Option<Self>, mpv::Error> {
        player.load_with_browser_session(url, start, signed_in)?;
        if paused && let Err(error) = player.set_paused(true) {
            log::warn!("mpv: {error}");
        }
        Ok(Self::after_quick(player, start, paused))
    }

    /// The fallback of the load just started, when its lookup is a quick one.
    pub(super) fn after_quick(player: &Mpv, start: Option<f64>, paused: bool) -> Option<Self> {
        player.uses_quick_lookup().then(|| Self {
            load: player.load_id(),
            start,
            paused,
            shortcut: Shortcut::Quick,
            again: false,
        })
    }

    /// Whether another lookup could do better after this failure. It
    /// would meet the same limit, the same missing program and, after a
    /// lookup of today, the same age check.
    pub(super) fn can_help(&self, failure: mpv::Failure) -> bool {
        !super::requests::playback_was_limited(failure)
            && (self.shortcut == Shortcut::Known
                || !matches!(
                    failure,
                    mpv::Failure::AgeRestricted | mpv::Failure::YtdlMissing
                ))
    }

    /// Loads `url` again. Streams that failed to open are looked up afresh
    /// the `quick` way when there is one: YouTube refuses some for good
    /// (`YT-14`). After that only the complete way is left. Returns what the
    /// new load can still fall back on.
    pub(super) fn retry(
        self,
        player: &mut Mpv,
        url: &str,
        request: &mut PlaybackRequest,
        failure: mpv::Failure,
        quick: Option<&'static str>,
    ) -> Result<Option<Self>, mpv::Error> {
        let streams_failed = self.shortcut == Shortcut::Known
            || matches!(failure, mpv::Failure::Loading | mpv::Failure::Forbidden);
        let quick = quick.filter(|_| streams_failed && !self.again);
        player.set_quick_lookup(quick);
        player.load_with_browser_session(url, self.start, false)?;
        if self.paused
            && let Err(error) = player.set_paused(true)
        {
            log::warn!("mpv: {error}");
        }
        // It's the same admitted play attempt. Keep its permit and deadline.
        request.load = player.load_id();
        request.after_quick = self.shortcut == Shortcut::Quick && quick.is_none();
        Ok(
            Self::after_quick(player, self.start, self.paused).map(|next| Self {
                again: true,
                ..next
            }),
        )
    }
}

/// Updates the remembered playback browser and clears any bot-check recovery
/// state that belonged to an earlier account or browser session, including a
/// pending `Loaded` confirmation on the in-flight playback request.
pub(super) fn update_playback_cookies(
    playback_browser: &mut Option<String>,
    bot_check: &mut BotCheckRecovery,
    playback_request: Option<&mut PlaybackRequest>,
    browser: Option<String>,
) {
    if browser.is_none()
        || playback_browser
            .as_ref()
            .is_some_and(|previous| Some(previous) != browser.as_ref())
    {
        bot_check.clear_all();
        if let Some(request) = playback_request {
            request.invalidate_bot_check_fallback();
        }
    } else {
        // A newly resolved browser session must never inherit an older
        // 30-minute window, while keeping videos recorded while startup
        // cookie resolution was still in flight.
        bot_check.clear_window();
    }
    *playback_browser = browser;
}

impl App {
    /// Which browser's session mpv's yt-dlp falls back on for a video
    /// YouTube refuses signed out; `None` forgets it.
    pub(crate) fn set_playback_cookies(&mut self, browser: Option<String>) {
        if browser.is_some() {
            log::debug!("signed-in playback retry enabled");
        }
        update_playback_cookies(
            &mut self.playback_browser,
            &mut self.bot_check,
            self.playback_request.as_mut(),
            browser.clone(),
        );
        if let Some(player) = &mut self.player {
            player.set_cookies_from_browser(browser.clone());
        }
        for (_, slot) in self.warm_pool.slots_mut() {
            slot.player.set_cookies_from_browser(browser.clone());
        }
    }

    pub(super) fn retry_signed_in_playback(
        &mut self,
        intent: RequestIntent,
        enable_captions: bool,
    ) -> bool {
        let Ok(request) = self
            .backend
            .begin_playback(intent == RequestIntent::UserInitiated)
        else {
            return false;
        };
        let Some(player) = &mut self.player else {
            return false;
        };
        let paused = player.status().paused;
        let retried = player.retry_signed_in().unwrap_or_else(|error| {
            log::warn!("mpv: {error}");
            false
        });
        if retried
            && paused
            && let Err(error) = player.set_paused(true)
        {
            log::warn!("mpv: {error}");
        }
        self.playback_request = retried.then(|| {
            let mut request = PlaybackRequest::new(
                player.load_id(),
                request,
                Instant::now(),
                self.backend.context(),
            );
            request.enable_captions = enable_captions;
            request
        });
        retried
    }
}
