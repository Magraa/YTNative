//! What mpv has to say: loads, failures, the end of a video and yt-dlp's
//! answer.

use super::fallback::Shortcut;
use super::requests::{failure_message_for_load, playback_was_limited};
use super::with_account::account_can_help;
use super::{
    App, CachedStreams, Command, Instant, Mpv, PlaybackRequest, PlaylistAdvance, VideoSurface,
    failure_message, mpv, ytdlp,
};

use ytnative_youtube::backoff::RequestIntent;

impl App {
    /// Takes in what mpv has to say.
    pub(crate) fn poll_player(&mut self) {
        self.poll_warm_pool();
        let Some(player) = &mut self.player else {
            return;
        };
        if self.pending_local_playback.is_some()
            && !self.state.audio_only
            && self
                .surface
                .as_ref()
                .is_some_and(VideoSurface::renderer_pending)
        {
            return;
        }
        if let Some(local) = self.pending_local_playback.take() {
            self.state.player_error = player
                .load_direct(&mpv::DirectLoad {
                    primary_url: &local.path.to_string_lossy(),
                    audio_url: None,
                    user_agent: None,
                    sub_files: &local.subtitles,
                    request_size: None,
                    start: local.start,
                    paused: local.paused,
                })
                .err()
                .map(|error| error.to_string());
            self.state.playing_local = self.state.player_error.is_none();
        }
        let now = Instant::now();
        if PlaybackRequest::cancel_if_expired(&mut self.playback_request, player, now) {
            self.direct_fallback = None;
            self.playback_deferred = true;
            self.playback_report.cancel();
            self.state.player_error = Some("The request timed out. Retry.".into());
            if let Some(surface) = &self.surface {
                surface.forget();
            }
        } else if let Some(deadline) = self
            .playback_request
            .as_ref()
            .and_then(|request| request.deadline)
        {
            self.backend
                .context()
                .request_repaint_after(deadline.saturating_duration_since(now));
        }
        let elapsed = now.saturating_duration_since(self.playback_tick);
        self.playback_tick = now;
        let events = player.poll();
        if !self.state.playing_local {
            self.buffer_policy
                .update(player, self.state.settings.playback_buffer, now);
        }
        // yt-dlp's answer is there once a video has loaded.
        let json = events.iter().find_map(|event| match event {
            mpv::Event::Loaded(load) => player.take_ytdl_json(*load),
            _ => None,
        });
        // The complete lookup opened what the quick one could not.
        let mut made_up_for_quick = false;
        for event in events {
            match event {
                mpv::Event::Started => {
                    log::debug!("the video plays");
                    self.playback_report.started(
                        self.backend.session_epoch(),
                        self.state.signed_in(),
                        self.state.settings.history_sync,
                    );
                }
                mpv::Event::Loaded(load) => {
                    if let Some(request) = &mut self.playback_request
                        && request.loaded(load)
                    {
                        self.bot_check.mark_signed_in_required(now);
                    }
                    if let Some(fallback) = self
                        .direct_fallback
                        .take_if(|fallback| fallback.load == load)
                        && fallback.shortcut == Shortcut::Quick
                    {
                        self.quick_lookup.worked();
                    }
                    made_up_for_quick |= self.playback_request.as_mut().is_some_and(|request| {
                        request.load == load && std::mem::take(&mut request.after_quick)
                    });
                    self.state.player_error = None;
                    if self.playback_request.as_mut().is_some_and(|request| {
                        request.load == load && std::mem::take(&mut request.enable_captions)
                    }) {
                        if let Some(player) = &mut self.player {
                            player.refresh_subtitles();
                        }
                        self.enable_loaded_captions();
                    } else {
                        self.captions_after_load();
                    }
                    if !self.state.audio_only
                        && let Some(surface) = &self.surface
                    {
                        surface.allow_frames();
                    }
                }
                mpv::Event::Failed(load, failure) => {
                    let Some(mut request) = self
                        .playback_request
                        .take_if(|request| request.load == load)
                    else {
                        if self.state.playing_local
                            && self
                                .player
                                .as_ref()
                                .is_some_and(|player| player.load_id() == load)
                        {
                            self.playback_report.cancel();
                            self.state.player_error = Some(failure_message(failure).into());
                        }
                        continue;
                    };
                    if let Some(fallback) = self
                        .direct_fallback
                        .take_if(|fallback| fallback.load == load)
                    {
                        self.active_streams = None;
                        if fallback.shortcut == Shortcut::Known
                            && let Some(video) = &self.state.watching
                        {
                            self.look_ahead.forget(&video.id, now);
                        }
                        if fallback.can_help(failure)
                            && let (Some(player), Some(video)) =
                                (&mut self.player, &self.state.watching)
                        {
                            let quick = self.quick_lookup.args(video.live);
                            match fallback.retry(player, &video.url(), &mut request, failure, quick)
                            {
                                Ok(next) => {
                                    self.direct_fallback = next;
                                    self.playback_request = Some(request);
                                    log::info!("the streams failed; looking the video up again");
                                    continue;
                                }
                                Err(error) => log::warn!("mpv: {error}"),
                            }
                        }
                    }
                    if failure == mpv::Failure::BotCheck
                        && let Some(player) = &mut self.player
                        && super::fallback::retry_bot_check_signed_in(player, &mut request)
                    {
                        self.playback_request = Some(request);
                        log::info!("refused signed out ({failure:?}); trying signed in");
                        continue;
                    }
                    let account = account_can_help(failure)
                        && self.has_account_lookup(self.state.watching_live());
                    let (start, paused) = self
                        .player
                        .as_ref()
                        .map(|player| (player.load_start(), player.status().paused))
                        .unwrap_or_default();
                    if account && failure == mpv::Failure::BotCheck {
                        log::info!("refused signed out ({failure:?}); trying the account");
                        // The same admitted play: a pause follows only when
                        // the account is refused too.
                        self.wait_for_account(request.into_permit(), failure, start, paused);
                        continue;
                    }
                    let was_signed_in = self.player.as_ref().is_some_and(Mpv::is_signed_in);
                    if playback_was_limited(failure) && was_signed_in {
                        self.bot_check.clear_window();
                    }
                    let enable_captions = request.enable_captions;
                    let intent = request.failed(failure);
                    if failure == mpv::Failure::BotCheck
                        && let Some(video) = &self.state.watching
                    {
                        self.bot_check.record_bot_check(video.id.clone());
                    }
                    // An age restriction or unavailable video already proved
                    // YouTube answered this load; try the browser session once.
                    let retried = matches!(
                        failure,
                        mpv::Failure::AgeRestricted | mpv::Failure::Unavailable
                    ) && self.retry_signed_in_playback(intent, enable_captions);
                    if retried {
                        log::info!("refused signed out ({failure:?}); trying signed in");
                    } else if account
                        && let Ok(permit) = self
                            .backend
                            .begin_playback(intent == RequestIntent::UserInitiated)
                    {
                        log::info!("refused signed out ({failure:?}); trying the account");
                        self.wait_for_account(permit, failure, start, paused);
                    } else {
                        self.playback_report.cancel();
                        self.state.player_error =
                            Some(failure_message_for_load(failure, was_signed_in).into());
                    }
                }
                mpv::Event::Idle => {
                    if (self.state.watching.is_none() || self.playback_deferred)
                        && let Some(surface) = &self.surface
                    {
                        surface.release_renderer();
                    }
                }
                mpv::Event::Finished => {
                    self.clear_sponsor_mute();
                    if let Some(video) = &self.state.watching {
                        self.state.library.mark_finished(&video.id);
                        self.save_library();
                    }
                    if (self.state.settings.autoplay || !self.state.queue.is_empty())
                        && !self.await_playlist_page(PlaylistAdvance::Autoplay)
                    {
                        self.start_autoplay();
                    }
                }
            }
        }
        if let Some(player) = &self.player {
            let playing = player.is_playing() && self.state.player_error.is_none();
            if self.playback_report.advance(
                self.backend.session_epoch(),
                self.state.signed_in(),
                self.state.settings.history_sync,
                playing,
                elapsed,
            ) && let Some(video) = &self.state.watching
            {
                self.backend.send(Command::MarkWatched {
                    id: video.id.clone(),
                    session: self.backend.session_epoch(),
                });
            }
        }
        if let Some(json) = json {
            let mut loaded = ytdlp::ytdl_loaded(&json);
            let streams = loaded.streams.take();
            let signed_in = self.player.as_ref().is_some_and(Mpv::is_signed_in);
            let same_video = self.show_looked_up(loaded);
            if same_video && !signed_in && !self.state.watching_live() {
                self.active_streams = streams.map(|streams| CachedStreams {
                    streams,
                    quality: self.state.settings.quality,
                    audio_only: self.state.audio_only,
                });
            }
        }
        // A live stream never had a quick lookup to miss.
        if made_up_for_quick && !self.state.watching_live() {
            self.quick_lookup.failed();
        }
    }

    /// Takes yt-dlp's details into the video being watched: the resolutions
    /// offered, and what a video opened from a link or a list lacked.
    /// Returns whether they were for that video.
    pub(super) fn show_looked_up(&mut self, loaded: ytdlp::YtdlLoaded) -> bool {
        // Kept from before a quality change until there is news.
        self.state.resolutions = loaded.resolutions;
        let (Some(details), Some(watching)) = (loaded.video, self.state.watching.as_mut()) else {
            return false;
        };
        if details.id != watching.id {
            return false;
        }
        watching.complete_from(&details);
        // Whether it is live now: a list may still call a finished
        // stream live.
        watching.live = details.live;
        let watching = watching.clone();
        self.state.video_tabs.update(&watching);
        self.state.library.update_video(&watching);
        self.recheck_topic_search_history();
        self.save_library();
        self.sync_started_video_speed();
        true
    }
}
