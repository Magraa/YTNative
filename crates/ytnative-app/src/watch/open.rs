//! Opening a video: its player slot, the list it plays from, where it
//! starts, and the requests for its streams and details.

use super::preload::prepare_slot_for_warm;
use super::{
    App, AwaitedStreams, BufferPolicy, CachedStreams, Command, CommentsKey, DETAILS_FRESH,
    DirectFallback, Fetch, Instant, Mpv, Page, PlaybackRequest, State, Video, View, WarmSlot,
    apply_playback_buffer, history_sync, mpv, player, util,
};
use crate::navigation::Location;
use ytnative_logic::warm_pool::AcquireResult;

/// How a video open was triggered, which decides what Back returns to.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum OpenOrigin {
    /// A listing, link, Next/Previous or autoplay: the page left, the watch
    /// page included, is a place to go back to.
    List,
    /// Selecting a tab.
    Tab,
    /// Back or Forward, or the mini player advancing under the page
    /// browsed: records nothing.
    Restore,
}

impl State {
    /// Opening a video from the list on screen makes that list the one
    /// playing: its rows play next, and a playlist keeps its continuation.
    pub(super) fn play_from_list(&mut self, video: &Video) {
        self.playing_playlist = match &self.page {
            Some(Page::Playlist { id, .. }) if self.view == View::Playlist => Some(id.clone()),
            _ => None,
        };
        self.playing_more = if self.playing_playlist.is_some() {
            self.page_more.clone()
        } else {
            None
        };
        self.playing_more_state = Fetch::Idle;
        self.up_next = visible_videos(self, video);
        self.up_next_recommended = self.recommends(video);
    }

    /// Whether the list on screen that holds `video` is For you.
    fn recommends(&self, video: &Video) -> bool {
        self.view == View::Home
            && self.feed_filter == ytnative_core::model::FeedFilter::ForYou
            && !video.short
    }

    /// Leaves what belonged to the video watched before `id`.
    pub(super) fn start_watching(&mut self, id: &str) {
        // What plays now leaves the queue.
        self.queue.retain(|queued| queued.id != id);
        self.autoplay = None;
        self.playback_loop = false;
        self.mini_closed = false;
        self.watch_scroll_to_video = true;
        self.watch_restore_scroll = None;
        self.player_menu = crate::PlayerMenu::Closed;
        self.segments.clear();
        self.segments_loaded = false;
        self.skipped.clear();
    }
}

impl App {
    pub(crate) fn open(&mut self, video: Video) {
        self.open_with_intent(video, true);
    }

    pub(crate) fn open_with_intent(&mut self, video: Video, allow_probe: bool) {
        self.open_video(video, allow_probe, OpenOrigin::List);
    }

    pub(crate) fn open_video(&mut self, mut video: Video, allow_probe: bool, origin: OpenOrigin) {
        let local_file = (!video.live)
            .then(|| self.state.local_download_file(&video.id))
            .flatten();
        let warm_hit =
            !video.live && self.player.is_some() && self.warm_pool.contains_warm(&video.id);
        let admission = if warm_hit || local_file.is_some() {
            None
        } else {
            self.player
                .as_ref()
                .map(|_| self.backend.begin_playback(allow_probe))
        };
        if !allow_probe && matches!(admission, Some(Err(_))) {
            return;
        }
        self.pending_local_playback = None;
        self.awaited_streams = None;
        self.playback_deferred = false;
        log::debug!("opening video");
        self.playback_report = history_sync::PlaybackReport::default();
        self.playback_tick = Instant::now();
        self.buffer_policy = BufferPolicy::default();
        self.remember_position();
        let outgoing_muted = self
            .player
            .as_ref()
            .is_some_and(|p| self.state.carried_mute(p.status().muted));
        self.clear_sponsor_mute();
        let slide = (origin == OpenOrigin::List)
            .then(|| self.state.slide_to(&video))
            .flatten();
        let outgoing_live = self.state.watching_live();
        let outgoing_loaded = self.player.as_ref().is_some_and(Mpv::has_loaded_file)
            && self.state.player_error.is_none();
        let keep_outgoing = matches!(origin, OpenOrigin::Tab)
            || self.state.video_tabs.will_keep_active_on_open(&video.id);
        // A video opened over the watch page makes the page left a place to
        // go back to; captured before the outgoing tab stashes its list.
        let step = (origin == OpenOrigin::List)
            .then(|| Location::step(&self.state, &video.id, keep_outgoing))
            .flatten();
        let outgoing_id = if keep_outgoing
            && let Some(playing) = self.state.watching.as_ref().map(|v| v.id.clone())
            && playing != video.id
            && self.state.video_tabs.video(&playing).is_some()
        {
            let snapshot = self.capture_tab_snapshot();
            self.state.video_tabs.stash(&playing, snapshot);
            Some(playing)
        } else {
            None
        };
        let can_demote = outgoing_id.is_some()
            && outgoing_loaded
            && !outgoing_live
            && !self.backend.memory_pressure();
        let now_secs = self.warm_clock_secs();
        let mut promoted_warm = false;
        let mut promoted_local = false;
        if warm_hit {
            if can_demote
                && let Some(playing) = outgoing_id
                && let Some(mut outgoing_player) = self.player.take()
            {
                let outgoing_surface = self.surface.take();
                prepare_slot_for_warm(&mut outgoing_player, outgoing_surface.as_ref());
                let outgoing = WarmSlot {
                    player: outgoing_player,
                    surface: outgoing_surface,
                    playing_local: self.state.playing_local,
                };
                match self
                    .warm_pool
                    .swap_warm(&video.id, playing, outgoing, now_secs)
                {
                    Ok(target) => {
                        self.player = Some(target.player);
                        self.surface = target.surface;
                        promoted_warm = true;
                        promoted_local = target.playing_local;
                    }
                    Err(outgoing) => {
                        self.player = Some(outgoing.player);
                        self.surface = outgoing.surface;
                    }
                }
            } else if let Some(target) = self.warm_pool.take_warm(&video.id) {
                if let Some(old_player) = self.player.take() {
                    let mut old = WarmSlot {
                        player: old_player,
                        surface: self.surface.take(),
                        playing_local: self.state.playing_local,
                    };
                    old.stop();
                    let _ = self.warm_pool.park_idle(old);
                }
                self.player = Some(target.player);
                self.surface = target.surface;
                promoted_warm = true;
                promoted_local = target.playing_local;
            }
        } else if can_demote
            && let Some(playing) = outgoing_id
            && let Some(mut outgoing_player) = self.player.take()
        {
            let outgoing_surface = self.surface.take();
            prepare_slot_for_warm(&mut outgoing_player, outgoing_surface.as_ref());
            let outgoing = WarmSlot {
                player: outgoing_player,
                surface: outgoing_surface,
                playing_local: self.state.playing_local,
            };
            match self
                .warm_pool
                .demote_and_acquire(playing.clone(), outgoing, now_secs)
            {
                Ok(AcquireResult::ReuseIdle(slot))
                | Ok(AcquireResult::EvictedWarm { slot, .. }) => {
                    self.player = Some(slot.player);
                    self.surface = slot.surface;
                }
                Ok(AcquireResult::AllocateNew) => match self.spawn_player_slot() {
                    Ok((new_player, new_surface)) => {
                        self.player = Some(new_player);
                        self.surface = new_surface;
                    }
                    Err(error) => {
                        log::warn!("could not spawn warm mpv slot: {error}");
                        if let Some(restored) = self.warm_pool.take_warm(&playing) {
                            self.player = Some(restored.player);
                            self.surface = restored.surface;
                        }
                    }
                },
                Err(outgoing) => {
                    self.player = Some(outgoing.player);
                    self.surface = outgoing.surface;
                }
            }
        }
        let snapshot = self.state.video_tabs.take_context(&video.id);
        self.active_streams = None;
        self.direct_fallback = None;
        let (playing_context, playback_snapshot, watch_snapshot, cached_streams) = match snapshot {
            Some(snapshot) => (
                Some(snapshot.playing),
                Some(snapshot.playback),
                Some(snapshot.watch),
                snapshot.cached_streams,
            ),
            None => (None, None, None, None),
        };
        match origin {
            OpenOrigin::Tab => {
                if self.state.view != View::Watch {
                    self.push_location();
                }
                // Drops the answers to page requests for the list left.
                self.playing_generation += 1;
                self.state
                    .give_playing_context(playing_context.unwrap_or_default());
            }
            OpenOrigin::List | OpenOrigin::Restore => {
                if origin == OpenOrigin::List && self.state.view != View::Watch {
                    self.playing_generation += 1;
                    self.state.play_from_list(&video);
                    self.push_location();
                } else if let Some(step) = step {
                    self.push(step);
                }
                self.state.playing_waiting = None;
            }
        }
        self.state.start_watching(&video.id);
        let target_audio_only = if promoted_warm {
            self.player.as_ref().is_some_and(Mpv::audio_only)
        } else {
            self.state.opens_audio_only(playback_snapshot.as_ref())
        };
        if self.state.audio_only != target_audio_only
            || (!promoted_warm
                && self
                    .player
                    .as_ref()
                    .is_some_and(|p| p.audio_only() != target_audio_only))
        {
            self.state.audio_only = target_audio_only;
            if !promoted_warm
                && let Some(player) = &mut self.player
                && let Err(error) = player.set_audio_only(target_audio_only)
            {
                log::warn!("mpv: {error}");
            }
        }
        if let Some(player) = &mut self.player {
            if let Err(error) = player.set_background(false) {
                log::warn!("mpv: {error}");
            }
            if let Err(error) = player.set_pip_open(self.state.pip_open) {
                log::warn!("mpv: {error}");
            }
        }
        self.captions_pending = false;
        // A video opened from a link knows only its id; the history may know
        // more until yt-dlp answers.
        self.state.complete_from_history(&mut video);
        self.state.video_tabs.open(video.clone());
        let start = playback_snapshot
            .as_ref()
            .and_then(|p| p.position)
            .or_else(|| self.state.resume_position(&video.id));
        let restore_paused = playback_snapshot.as_ref().is_some_and(|p| p.paused);
        self.state
            .record_watch_for_feed(video.clone(), util::now(), &mut self.generations);
        self.recheck_topic_search_history();
        self.save_library();

        self.state.view = View::Watch;
        self.state.seek_preview = None;
        self.state.resolutions.clear();
        // The watch page's other panes start fresh unless restored from a tab snapshot.
        self.reset_watch_panes();
        self.state.comments_visitor_data = None;
        self.state.comment_pages.clear();
        self.state.comment_image_refreshes.clear();
        self.state.description_open = false;
        self.state.comments_open.clear();
        let restored = watch_snapshot
            .map(|watch| self.state.restore_watch_snapshot(watch))
            .unwrap_or_default();
        if self.state.settings.sponsorblock && !video.live && !restored.segments {
            self.backend.send(Command::LoadSegments(video.id.clone()));
        }
        self.state.request_dearrow(&video.id);
        // A live stream starts at its live edge, not where it was left.
        let start = start.filter(|_| !video.live);
        self.state.short_slide = slide;
        if !promoted_warm && let Some(surface) = &self.surface {
            if self.state.short_slide.is_some() {
                surface.keep_picture();
            }
            surface.forget();
        }
        if self.state.pip_open
            && let Some(surface) = &self.surface
        {
            surface.set_viewport(Some(player::pip_viewport_id()));
        }
        let manual_speed = playback_snapshot
            .as_ref()
            .and_then(|p| p.manual_speed)
            .filter(|_| !video.live);
        let initial_speed = manual_speed.unwrap_or_else(|| self.state.target_speed_for(&video));
        self.speed_manual = manual_speed.is_some();
        self.applied_speed_live = video.live;
        self.speed_channel_applied = !video.live && video.channel_id.is_some();
        let looping = self.state.playback_loop || self.state.loops_short(&video);
        let mut looked_up = None;
        // Opened below, once this is the video being watched.
        let with_account = self.plays_with_account(video.live);
        let mut account_request = None;
        if let Some(player) = &mut self.player {
            apply_playback_buffer(player, self.state.settings.playback_buffer);
            if let Err(error) = player.set_volume(self.state.settings.volume) {
                log::warn!("mpv: {error}");
            }
            if let Err(error) = player.set_muted(outgoing_muted) {
                log::warn!("mpv: {error}");
            }
            if let Err(error) = player.set_max_resolution(self.state.settings.quality.limit()) {
                log::warn!("mpv: {error}");
            }
            if let Err(error) =
                player.set_caption_languages(player::caption_languages(&self.state.settings))
            {
                log::warn!("mpv: {error}");
            }
            if let Err(error) = player.set_looping(looping) {
                log::warn!("mpv: {error}");
            }
            let _ = player.set_caption_style(
                self.state.settings.caption_scale,
                self.state.settings.caption_background,
            );
            if let Err(error) = player.set_speed(initial_speed) {
                log::warn!("mpv: {error}");
            }
            if promoted_warm {
                self.playback_request = None;
                self.state.player_error = None;
                self.active_streams = cached_streams;
                self.state.playing_local = promoted_local;
                if let Err(error) = player.set_paused(restore_paused) {
                    log::warn!("mpv: {error}");
                }
            } else if let Some(local_path) = local_file {
                self.queue_local_playback(&video.id, local_path, start, restore_paused);
            } else {
                self.state.playing_local = false;
                match admission.expect("playback admission requires a player") {
                    Ok(request) if with_account => account_request = Some(request),
                    Ok(request) => {
                        let now = Instant::now();
                        let session = self
                            .bot_check
                            .select_session(&video.id, &request, player, now);
                        let signed_in = session.uses_browser_session();
                        let quality = self.state.settings.quality;
                        let mut streams = (!video.live && !signed_in)
                            .then_some(cached_streams)
                            .flatten()
                            .filter(|cached| {
                                cached.matches(quality, target_audio_only, util::now())
                            });
                        let quick = self.quick_lookup.args(video.live).filter(|_| !signed_in);
                        player.set_quick_lookup(quick);
                        let ahead = streams.is_none() && quick.is_some();
                        if ahead {
                            looked_up = self.look_ahead.open(&video.id, quality, util::now());
                            streams = looked_up
                                .as_ref()
                                .and_then(|loaded| loaded.streams.clone())
                                .map(|streams| {
                                    CachedStreams::looked_up(streams, quality, target_audio_only)
                                });
                        }
                        self.playback_request = None;
                        if ahead
                            && streams.is_none()
                            && !request.is_probe()
                            && self.look_ahead.is_running(&video.id, quality)
                        {
                            log::debug!("waiting for the lookup already running");
                            let ctx = self.backend.context();
                            match AwaitedStreams::wait(
                                player,
                                &video.id,
                                request,
                                start,
                                restore_paused,
                                ctx,
                            ) {
                                Ok(awaited) => {
                                    self.state.player_error = None;
                                    self.awaited_streams = Some(awaited);
                                }
                                Err(error) => self.state.player_error = Some(error.to_string()),
                            }
                        } else {
                            log::debug!(
                                "streams {}",
                                match (&streams, quick) {
                                    (Some(_), _) => "were ready",
                                    (None, Some(_)) => "need a quick lookup",
                                    (None, None) => "need a complete lookup",
                                }
                            );
                            let opened = match &streams {
                                Some(cached) => DirectFallback::open(
                                    player,
                                    &cached.streams,
                                    start,
                                    restore_paused,
                                )
                                .map(Some),
                                None => DirectFallback::look_up(
                                    player,
                                    &video.url(),
                                    start,
                                    restore_paused,
                                    signed_in,
                                ),
                            };
                            match opened {
                                Ok(fallback) => {
                                    self.state.player_error = None;
                                    self.active_streams = streams;
                                    self.direct_fallback = fallback;
                                    let mut playback = PlaybackRequest::new(
                                        player.load_id(),
                                        request,
                                        now,
                                        self.backend.context(),
                                    );
                                    playback.bot_check_fallback =
                                        session.confirms_bot_check_recovery();
                                    self.playback_request = Some(playback);
                                }
                                Err(error) => self.state.player_error = Some(error.to_string()),
                            }
                        }
                    }
                    Err(message) => {
                        if let Err(error) = player.stop() {
                            log::warn!("mpv: {error}");
                        }
                        self.playback_request = None;
                        self.playback_deferred = true;
                        self.state.player_error = Some(message.into());
                    }
                }
            }
        }
        let id = video.id.clone();
        self.state.watching = Some(video);
        if let Some(request) = account_request {
            self.wait_for_account(request, mpv::Failure::BotCheck, start, restore_paused);
        }
        if let Some(loaded) = looked_up {
            self.show_looked_up(loaded);
        }
        self.state.save_targets = Fetch::Idle;
        self.state.share_at_time = false;
        self.state.extras = Fetch::Idle;
        self.state.captions = player::Captions::default();
        if promoted_warm {
            self.captions_after_return();
        }
        self.state.transcript_open = false;
        self.state.transcript_query.clear();
        self.load_rating();
        if restored.details {
            if !restored.comments
                && let Some(details) = self.state.details.ready()
                && let Some(token) = details.comments_token.clone()
            {
                let visitor_data = details.visitor_data.clone();
                self.state.comments = Fetch::Loading;
                self.state.comments_visitor_data = visitor_data.clone();
                self.backend.send(Command::LoadComments {
                    generation: self.details_generation,
                    key: CommentsKey::Top,
                    video_id: id,
                    token,
                    allow_probe: false,
                    visitor_data,
                });
            }
        } else {
            match self.details_cache.get(&id, util::now(), DETAILS_FRESH) {
                Some(details) => self.show_details(details.clone()),
                None => {
                    if let Some(offline) = self.state.offline_details_for(&id) {
                        self.state.details = Fetch::Ready(offline);
                    }
                    self.backend.send(Command::LoadDetails {
                        generation: self.details_generation,
                        id,
                        allow_probe: false,
                    });
                }
            }
        }
    }
}

/// The videos on screen, to offer as Up next beside one of them.
pub(super) fn visible_videos(state: &State, opening: &Video) -> Vec<Video> {
    match state.view {
        View::Home => {
            let listing = if opening.short {
                &state.shorts
            } else if state.recommends(opening) {
                &state.for_you
            } else {
                &state.feed
            };
            listing
                .items()
                .iter()
                .filter(|video| state.shows_feed_video(video))
                .cloned()
                .collect()
        }
        // A Short is followed by Shorts and a video by videos, as on YouTube.
        View::Results => state
            .results
            .items()
            .iter()
            .filter(|video| video.short == opening.short)
            .cloned()
            .collect(),
        View::Liked => state.visible_liked().into_iter().cloned().collect(),
        View::Channel | View::Playlist => state.page_videos.items().to_vec(),
        View::WatchLater => state.visible_watch_later().into_iter().cloned().collect(),
        View::History => state
            .history_rows()
            .iter()
            .map(|row| row.video.clone())
            .collect(),
        View::Downloads => state
            .downloads
            .items
            .iter()
            .filter(|record| {
                matches!(
                    record.state,
                    ytnative_storage::downloads::DownloadState::Finished { .. }
                )
            })
            .map(|record| record.video.clone())
            .collect(),
        _ => Vec::new(),
    }
}
