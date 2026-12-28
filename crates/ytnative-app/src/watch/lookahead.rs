//! Looking videos up before they are opened.
//!
//! Most of the wait between a click and the picture is yt-dlp finding the
//! video's streams. [`LookAhead`] keeps the answers for the few videos most
//! likely to be opened next (the next Shorts, the video that follows, the
//! first results, the card under the pointer), so opening one of them only
//! has to load the stream. It decides which to look up and when to hold
//! back; the backend runs the lookups.

use super::{
    App, CachedStreams, Command, DirectFallback, Duration, Instant, Mpv, PlaybackRequest, Quality,
    State, Video, View, mpv, util, ytdlp,
};
use std::collections::{HashMap, VecDeque};
use ytnative_core::download::DownloadError;
use ytnative_youtube::backoff::RequestPermit;

/// Answers kept, the oldest dropped first; each is a few kilobytes.
const KEPT: usize = 24;
/// Lookups running at once. Each is a yt-dlp process.
const AT_ONCE: usize = 2;
/// Lookups nobody has used yet allowed in [`UNUSED_WINDOW`]: what keeps a
/// pointer wandering over a page from turning into a stream of requests.
const UNUSED_LIMIT: usize = 30;
const UNUSED_WINDOW: Duration = Duration::from_secs(10 * 60);
/// How long looking ahead rests when YouTube asks for a check, limits
/// requests, or yt-dlp is missing.
const REST: Duration = Duration::from_secs(30 * 60);
/// How long a video whose lookup failed is left alone.
const RETRY_AFTER: Duration = Duration::from_secs(10 * 60);
/// How long the card last under the pointer stays a candidate.
const POINTED_FOR: Duration = Duration::from_secs(3);
/// The next video is looked up this long before the current one ends.
const NEXT_BEFORE_END: f64 = 90.0;
/// How long an opened video waits for a lookup already running before it
/// goes through mpv's own. An answer usually takes 3 to 6 seconds in all; on
/// a busy computer these low-priority lookups can take far longer.
const AWAITED_FOR: Duration = Duration::from_secs(12);
/// The same for a lookup with the account, which the backend ends itself
/// before this and which has nothing to fall back on.
const ACCOUNT_FOR: Duration = Duration::from_secs(75);

/// A video looked up and ready to open.
struct Found {
    id: String,
    quality: Quality,
    loaded: ytdlp::YtdlLoaded,
}

impl Found {
    fn streams(&self, quality: Quality, now: i64) -> Option<&ytdlp::StreamUrls> {
        self.loaded
            .streams
            .as_ref()
            .filter(|streams| self.quality == quality && streams.is_fresh(now))
    }
}

struct Running {
    id: String,
    quality: Quality,
}

#[derive(Default)]
pub(crate) struct LookAhead {
    found: VecDeque<Found>,
    running: Vec<Running>,
    /// The lookups started lately that no play has used.
    unused: VecDeque<(Instant, String)>,
    failed: HashMap<String, Instant>,
    resting_until: Option<Instant>,
    pointed: Option<(String, Instant)>,
}

impl LookAhead {
    /// The pointer has settled on this video's card.
    pub(crate) fn point_at(&mut self, id: String, now: Instant) {
        self.pointed = Some((id, now));
    }

    fn pointed_at(&self, now: Instant) -> Option<&str> {
        self.pointed
            .as_ref()
            .filter(|(_, since)| now.saturating_duration_since(*since) < POINTED_FOR)
            .map(|(id, _)| id.as_str())
    }

    /// Whether another lookup may start now.
    fn has_room(&mut self, now: Instant) -> bool {
        if self.running.len() >= AT_ONCE {
            return false;
        }
        if self.resting_until.is_some_and(|until| now < until) {
            return false;
        }
        while self
            .unused
            .front()
            .is_some_and(|(at, _)| now.saturating_duration_since(*at) >= UNUSED_WINDOW)
        {
            self.unused.pop_front();
        }
        self.unused.len() < UNUSED_LIMIT
    }

    /// Whether `id` still has to be looked up at `quality`.
    fn lacks(&self, id: &str, quality: Quality, now: Instant, unix_now: i64) -> bool {
        !self.is_running(id, quality)
            && !self
                .found
                .iter()
                .any(|found| found.id == id && found.streams(quality, unix_now).is_some())
            && self
                .failed
                .get(id)
                .is_none_or(|at| now.saturating_duration_since(*at) >= RETRY_AFTER)
    }

    fn start(&mut self, id: &str, quality: Quality, now: Instant) {
        self.failed.remove(id);
        self.running.push(Running {
            id: id.to_owned(),
            quality,
        });
        self.unused.push_back((now, id.to_owned()));
    }

    /// Whether a lookup of `id` at `quality` is on its way.
    pub(super) fn is_running(&self, id: &str, quality: Quality) -> bool {
        self.running
            .iter()
            .any(|running| running.id == id && running.quality == quality)
    }

    /// Takes in a lookup's answer.
    fn finish(
        &mut self,
        id: &str,
        result: Result<Box<ytdlp::YtdlLoaded>, DownloadError>,
        now: Instant,
    ) {
        let Some(index) = self.running.iter().position(|running| running.id == id) else {
            return;
        };
        let Running { id, quality } = self.running.remove(index);
        match result {
            // A live stream, or streams only mpv's own route can open.
            Ok(loaded) if loaded.streams.is_none() => self.fail(id, now),
            Ok(loaded) => {
                self.found.retain(|found| found.id != id);
                self.found.push_back(Found {
                    id,
                    quality,
                    loaded: *loaded,
                });
                while self.found.len() > KEPT {
                    self.found.pop_front();
                }
            }
            Err(error) => {
                log::debug!("looking a video up ahead failed: {error}");
                if matches!(
                    error,
                    DownloadError::BotCheck
                        | DownloadError::RateLimited
                        | DownloadError::YtdlpMissing
                ) {
                    self.resting_until = Some(now + REST);
                }
                self.fail(id, now);
            }
        }
    }

    fn fail(&mut self, id: String, now: Instant) {
        self.failed
            .retain(|_, at| now.saturating_duration_since(*at) < RETRY_AFTER);
        self.failed.insert(id, now);
    }

    /// The answer for a video being opened. It is kept, since the video may
    /// be opened again while its links last.
    pub(super) fn open(
        &mut self,
        id: &str,
        quality: Quality,
        unix_now: i64,
    ) -> Option<ytdlp::YtdlLoaded> {
        let found = self
            .found
            .iter()
            .find(|found| found.id == id && found.streams(quality, unix_now).is_some())?;
        self.unused.retain(|(_, unused)| unused != id);
        Some(found.loaded.clone())
    }

    /// Drops the answer for a video whose streams would not open.
    pub(super) fn forget(&mut self, id: &str, now: Instant) {
        self.found.retain(|found| found.id != id);
        self.fail(id.to_owned(), now);
    }
}

/// Whether the quick lookup keeps working on this connection. Three
/// failures in a row that the complete lookup had to make up for turn it
/// off until the app restarts, so a change at YouTube costs three slower
/// starts and not every one.
#[derive(Default)]
pub(crate) struct QuickLookup {
    failures: u8,
}

impl QuickLookup {
    const LIMIT: u8 = 3;

    pub(super) fn worked(&mut self) {
        self.failures = 0;
    }

    pub(super) fn failed(&mut self) {
        self.failures = self.failures.saturating_add(1);
        if self.failures == Self::LIMIT {
            log::warn!("the quick stream lookup keeps failing; using the complete one");
        }
    }

    fn usable(&self) -> bool {
        self.failures < Self::LIMIT
    }

    /// yt-dlp's arguments for opening a video signed out. A live stream has
    /// no quick lookup.
    pub(crate) fn args(&self, live: bool) -> Option<&'static str> {
        (self.usable() && !live).then_some(ytdlp::QUICK_EXTRACTOR_ARGS)
    }
}

/// A video opened while its lookup was already running: it starts when the
/// answer arrives, which is sooner than asking again.
pub(crate) struct AwaitedStreams {
    pub(super) id: String,
    permit: RequestPermit,
    start: Option<f64>,
    since: Instant,
    /// Why the signed-in account looks it up: how the video failed signed
    /// out. `None` is a lookup made ahead.
    refused: Option<mpv::Failure>,
}

impl AwaitedStreams {
    /// Leaves `player` idle until the answer for `id` arrives.
    pub(super) fn wait(
        player: &mut Mpv,
        id: &str,
        permit: RequestPermit,
        start: Option<f64>,
        paused: bool,
        ctx: &egui::Context,
    ) -> Result<Self, mpv::Error> {
        player.stop()?;
        player.set_paused(paused)?;
        ctx.request_repaint_after(AWAITED_FOR);
        Ok(Self {
            id: id.to_owned(),
            permit,
            start,
            since: Instant::now(),
            refused: None,
        })
    }

    /// The same for a lookup with the signed-in account.
    pub(super) fn wait_for_account(self, refused: mpv::Failure, ctx: &egui::Context) -> Self {
        ctx.request_repaint_after(ACCOUNT_FOR);
        Self {
            refused: Some(refused),
            ..self
        }
    }

    pub(super) fn for_account(&self) -> bool {
        self.refused.is_some()
    }

    fn is_late(&self, now: Instant) -> bool {
        let limit = if self.for_account() {
            ACCOUNT_FOR
        } else {
            AWAITED_FOR
        };
        now.saturating_duration_since(self.since) >= limit
    }

    pub(super) fn into_parts(self) -> (RequestPermit, Option<f64>, Option<mpv::Failure>) {
        (self.permit, self.start, self.refused)
    }
}

/// Whether a signed-out lookup can find this video's streams for later.
fn can_be_looked_up(video: &Video) -> bool {
    !video.live && !video.is_members_only()
}

impl State {
    /// The videos most likely to be opened next, best first. Empty places
    /// are `None`: this runs every frame and must not allocate.
    fn likely_next(&self, status: Option<&mpv::Status>) -> [Option<&Video>; 4] {
        let mut likely = [None; 4];
        if let Some(watching) = &self.watching {
            if self.loops_short(watching) {
                likely[0] = self.next_video();
                likely[1] = self
                    .following()
                    .iter()
                    .find(|video| video.short && likely[0].is_none_or(|next| next.id != video.id));
            } else {
                // A list being played through is followed for certain;
                // anything else only once its end is near.
                let listed = !self.queue.is_empty() || self.playing_playlist.is_some();
                let ending = status.is_some_and(|status| {
                    status.duration > 0.0 && status.duration - status.position < NEXT_BEFORE_END
                });
                if listed || (ending && self.settings.autoplay) {
                    likely[0] = self.next_video();
                }
            }
        }
        if self.view == View::Results {
            let results = self.results.items();
            let mut videos = results.iter().filter(|video| !video.short);
            likely[1] = likely[1].or_else(|| videos.next());
            likely[2] = videos.next();
            likely[3] = results.iter().find(|video| video.short);
        }
        likely
    }
}

impl App {
    /// Whether a play is still waiting for its streams or its first data.
    fn opening_video(&self) -> bool {
        self.awaited_streams.is_some()
            || (self.playback_request.is_some()
                && self.state.player_error.is_none()
                && self
                    .player
                    .as_ref()
                    .is_some_and(|player| !player.has_loaded_file()))
    }

    /// Whether answers looked up ahead could be used at all: they are
    /// signed out, and for the picture.
    fn looks_ahead(&self, now: Instant) -> bool {
        self.state.settings.look_ahead
            && !self.state.audio_only
            && self.player.is_some()
            && self.quick_lookup.args(false).is_some()
            && !self.bot_check.needs_session(now)
    }

    /// Starts the next lookup worth making. The video being opened always
    /// comes first: nothing starts beside it.
    pub(crate) fn look_ahead_tick(&mut self) {
        let now = Instant::now();
        if self
            .awaited_streams
            .as_ref()
            .is_some_and(|awaited| awaited.is_late(now))
        {
            let account = self
                .awaited_streams
                .as_ref()
                .filter(|awaited| awaited.for_account())
                .map(|awaited| awaited.id.clone());
            match account {
                Some(id) => self.account_streams_found(&id, Err(DownloadError::Interrupted)),
                None => self.open_awaited(None),
            }
        }
        if !self.looks_ahead(now) || self.opening_video() || !self.look_ahead.has_room(now) {
            return;
        }
        let quality = self.state.settings.quality;
        let unix_now = util::now();
        let wanted = {
            let status = self.player.as_ref().map(Mpv::status);
            let likely = self.state.likely_next(status);
            let pointed = self.look_ahead.pointed_at(now);
            pointed
                .into_iter()
                .chain(
                    likely
                        .into_iter()
                        .flatten()
                        .filter(|video| can_be_looked_up(video))
                        .map(|video| video.id.as_str()),
                )
                .find(|id| {
                    self.look_ahead.lacks(id, quality, now, unix_now)
                        && self
                            .state
                            .watching
                            .as_ref()
                            .is_none_or(|watching| watching.id != **id)
                        && !self.warm_pool.contains_warm(id)
                        && self.state.downloads.finished(id).is_none()
                })
                .map(str::to_owned)
        };
        let Some(id) = wanted else {
            return;
        };
        if self.backend.memory_pressure() {
            return;
        }
        log::debug!("looking a video up ahead");
        self.look_ahead.start(&id, quality, now);
        self.backend.send(Command::LookUpStreams {
            id,
            resolution: quality.limit(),
        });
    }

    /// A lookup's answer: kept for later, or opened now when its video is
    /// already waiting for it.
    pub(crate) fn streams_found(
        &mut self,
        id: &str,
        result: Result<Box<ytdlp::YtdlLoaded>, DownloadError>,
    ) {
        self.look_ahead.finish(id, result, Instant::now());
        if self
            .awaited_streams
            .as_ref()
            .is_some_and(|awaited| awaited.id == id && !awaited.for_account())
        {
            let loaded = self
                .look_ahead
                .open(id, self.state.settings.quality, util::now());
            self.open_awaited(loaded);
        }
    }

    /// Opens the video waiting for its lookup: with what was `found`, or
    /// through mpv's own lookup, the complete one, when that was nothing.
    fn open_awaited(&mut self, found: Option<ytdlp::YtdlLoaded>) {
        let Some(awaited) = self.awaited_streams.take() else {
            return;
        };
        let (Some(player), Some(video)) = (&mut self.player, &self.state.watching) else {
            return;
        };
        if video.id != awaited.id {
            return;
        }
        // Paused or resumed since: what the player says now holds.
        let paused = player.status().paused;
        let streams = found
            .as_ref()
            .and_then(|loaded| loaded.streams.clone())
            .filter(|_| !self.state.audio_only);
        let opened = match &streams {
            Some(streams) => DirectFallback::open(player, streams, awaited.start, paused).map(Some),
            None => {
                player.set_quick_lookup(None);
                DirectFallback::look_up(player, &video.url(), awaited.start, paused, false)
            }
        };
        match opened {
            Ok(fallback) => {
                self.playback_request = Some(PlaybackRequest::new(
                    player.load_id(),
                    awaited.permit,
                    Instant::now(),
                    self.backend.context(),
                ));
                self.direct_fallback = fallback;
                if let Some((streams, loaded)) = streams.zip(found) {
                    self.active_streams = Some(CachedStreams {
                        streams,
                        quality: self.state.settings.quality,
                        audio_only: false,
                    });
                    self.show_looked_up(loaded);
                }
            }
            Err(error) => self.state.player_error = Some(error.to_string()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const UNIX: i64 = 1_800_000_000;

    fn answer(expires_at: i64) -> Result<Box<ytdlp::YtdlLoaded>, DownloadError> {
        Ok(Box::new(ytdlp::YtdlLoaded {
            streams: Some(ytdlp::StreamUrls {
                primary_url: "https://video.example.invalid/v".to_owned(),
                audio_url: None,
                user_agent: None,
                request_size: None,
                expires_at,
            }),
            ..ytdlp::YtdlLoaded::default()
        }))
    }

    fn video(id: &str, short: bool) -> Video {
        Video {
            short,
            ..Video::from_id(id.to_owned())
        }
    }

    #[test]
    fn an_answer_is_used_only_at_its_quality_and_while_its_links_last() {
        let now = Instant::now();
        let mut ahead = LookAhead::default();
        assert!(ahead.lacks("one", Quality::Auto, now, UNIX));
        ahead.start("one", Quality::Auto, now);
        assert!(ahead.is_running("one", Quality::Auto));
        assert!(!ahead.is_running("one", Quality::Max(720)));
        assert!(!ahead.lacks("one", Quality::Auto, now, UNIX));

        ahead.finish("one", answer(UNIX + 3600), now);
        assert!(!ahead.is_running("one", Quality::Auto));
        assert!(ahead.open("one", Quality::Auto, UNIX).is_some());
        // Opening it again costs nothing either.
        assert!(ahead.open("one", Quality::Auto, UNIX).is_some());
        assert!(ahead.open("one", Quality::Max(720), UNIX).is_none());
        assert!(ahead.lacks("one", Quality::Max(720), now, UNIX));
        assert!(ahead.open("one", Quality::Auto, UNIX + 3599).is_none());
        assert!(ahead.lacks("one", Quality::Auto, now, UNIX + 3599));
    }

    #[test]
    fn at_most_two_run_at_once_and_unused_ones_are_limited() {
        let mut now = Instant::now();
        let mut ahead = LookAhead::default();
        for index in 0..UNUSED_LIMIT {
            assert!(ahead.has_room(now), "{index}");
            let id = index.to_string();
            ahead.start(&id, Quality::Auto, now);
            if index == 0 {
                assert!(ahead.has_room(now));
                ahead.start("beside", Quality::Auto, now);
                assert!(!ahead.has_room(now));
                ahead.finish("beside", answer(UNIX + 3600), now);
                ahead.open("beside", Quality::Auto, UNIX).unwrap();
            }
            ahead.finish(&id, answer(UNIX + 3600), now);
        }
        assert!(!ahead.has_room(now));
        // One that was used gives its place back.
        let last = (UNUSED_LIMIT - 1).to_string();
        ahead.open(&last, Quality::Auto, UNIX).unwrap();
        assert!(ahead.has_room(now));
        ahead.start("more", Quality::Auto, now);
        ahead.finish("more", answer(UNIX + 3600), now);
        assert!(!ahead.has_room(now));
        now += UNUSED_WINDOW;
        assert!(ahead.has_room(now));
        assert_eq!(ahead.found.len(), KEPT);
    }

    #[test]
    fn a_check_by_youtube_rests_it_and_a_failed_video_is_left_alone() {
        let now = Instant::now();
        let mut ahead = LookAhead::default();
        ahead.start("gone", Quality::Auto, now);
        ahead.finish("gone", Err(DownloadError::Unavailable), now);
        assert!(ahead.has_room(now));
        assert!(!ahead.lacks("gone", Quality::Auto, now, UNIX));
        assert!(ahead.lacks("gone", Quality::Auto, now + RETRY_AFTER, UNIX));

        // No streams the player can open directly: a live stream.
        ahead.start("live", Quality::Auto, now);
        ahead.finish("live", Ok(Box::default()), now);
        assert!(!ahead.lacks("live", Quality::Auto, now, UNIX));

        ahead.start("checked", Quality::Auto, now);
        ahead.finish("checked", Err(DownloadError::BotCheck), now);
        assert!(!ahead.has_room(now));
        assert!(ahead.has_room(now + REST));
    }

    #[test]
    fn the_card_under_the_pointer_counts_only_while_it_is_recent() {
        let now = Instant::now();
        let mut ahead = LookAhead::default();
        assert_eq!(ahead.pointed_at(now), None);
        ahead.point_at("one".to_owned(), now);
        assert_eq!(ahead.pointed_at(now), Some("one"));
        assert_eq!(ahead.pointed_at(now + POINTED_FOR), None);
    }

    #[test]
    fn three_quick_failures_in_a_row_turn_it_off() {
        let mut quick = QuickLookup::default();
        assert_eq!(quick.args(false), Some(ytdlp::QUICK_EXTRACTOR_ARGS));
        assert_eq!(quick.args(true), None);
        quick.failed();
        quick.failed();
        quick.worked();
        quick.failed();
        quick.failed();
        assert!(quick.args(false).is_some());
        quick.failed();
        assert_eq!(quick.args(false), None);
    }

    fn ids(likely: [Option<&Video>; 4]) -> Vec<&str> {
        likely
            .into_iter()
            .flatten()
            .map(|video| video.id.as_str())
            .collect()
    }

    #[test]
    fn a_short_is_followed_by_the_next_two() {
        let mut state = State {
            watching: Some(video("s1", true)),
            up_next: vec![
                video("s0", true),
                video("s1", true),
                video("s2", true),
                video("v1", false),
                video("s3", true),
                video("s4", true),
            ],
            view: View::Watch,
            ..State::default()
        };
        assert_eq!(ids(state.likely_next(None)), ["s2", "s3"]);
        state.queue.push(video("queued", false));
        assert_eq!(ids(state.likely_next(None)), ["queued", "s2"]);
    }

    #[test]
    fn a_video_is_followed_only_near_its_end_or_in_a_list() {
        let mut state = State {
            watching: Some(video("v1", false)),
            up_next: vec![video("v1", false), video("v2", false)],
            view: View::Watch,
            ..State::default()
        };
        let mut status = mpv::Status {
            duration: 600.0,
            position: 100.0,
            ..mpv::Status::default()
        };
        assert!(ids(state.likely_next(Some(&status))).is_empty());
        status.position = 520.0;
        assert_eq!(ids(state.likely_next(Some(&status))), ["v2"]);
        state.settings.autoplay = false;
        assert!(ids(state.likely_next(Some(&status))).is_empty());
        state.playing_playlist = Some("PLone".to_owned());
        status.position = 0.0;
        assert_eq!(ids(state.likely_next(Some(&status))), ["v2"]);
    }

    #[test]
    fn only_live_and_members_only_videos_are_not_looked_up() {
        let mut result = video("aaaaaaaaaaa", false);
        assert!(can_be_looked_up(&result));
        // What every ordinary search result says: confirmed public.
        result.members_only = Some(false);
        assert!(can_be_looked_up(&result));
        result.members_only = Some(true);
        assert!(!can_be_looked_up(&result));
        result.members_only = None;
        result.live = true;
        assert!(!can_be_looked_up(&result));
    }

    #[test]
    fn a_search_offers_its_first_two_videos_and_first_short() {
        let mut state = State {
            view: View::Results,
            ..State::default()
        };
        state.results = super::super::Listing::Ready(vec![
            video("v1", false),
            video("s1", true),
            video("s2", true),
            video("v2", false),
            video("v3", false),
        ]);
        assert_eq!(ids(state.likely_next(None)), ["v1", "v2", "s1"]);
    }
}
