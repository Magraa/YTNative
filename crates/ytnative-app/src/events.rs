//! What the backend has to say, taken in once a frame.

use super::{AccountState, App, Event, Fetch, PlaylistAdvance, images};

impl App {
    /// Takes in what the backend and mpv have to say.
    pub(crate) fn poll(&mut self) {
        // The themes folder changed on disk.
        if self.custom_themes.needs_reload() {
            self.load_themes();
        }
        if self.custom_themes.poll() {
            self.adopt_themes();
        }
        for event in self.backend.poll() {
            self.handle(event);
        }
        self.state.dismiss_clear_finished_after_navigation();
        self.poll_player();
    }

    fn handle(&mut self, event: Event) {
        match event {
            Event::YouTubeRequests(status) => self.state.youtube_requests = status,
            Event::HistoryMarked => {
                self.state.history_needs_refresh = true;
            }
            Event::PlayingPlaylist {
                generation,
                id,
                result,
            } => {
                match self.state.finish_playlist_page(
                    self.playing_generation,
                    generation,
                    &id,
                    result,
                ) {
                    Some(reason) if !self.await_playlist_page(reason) => match reason {
                        PlaylistAdvance::Manual => self.play_next(),
                        PlaylistAdvance::Autoplay if self.state.settings.autoplay => {
                            self.start_autoplay()
                        }
                        _ => {}
                    },
                    _ => {}
                }
            }
            Event::Extras { generation, result } if generation == self.details_generation => {
                self.state.extras = match result {
                    Ok(extras) => Fetch::Ready(extras),
                    Err(error) => Fetch::Failed(error),
                };
            }
            Event::Extras { .. } => {}
            Event::CaptionTracks { id, result } => self.caption_tracks_found(&id, result),
            Event::Captions { id, track, result } => self.captions_found(&id, &track, result),
            Event::Loaded {
                slot,
                generation,
                result,
            } => {
                if self.generations.get(&slot) == Some(&generation)
                    && self.state.accepts_loaded_slot(slot)
                {
                    self.fill(slot, result);
                }
            }
            Event::Details { generation, result } => self.on_details(generation, *result),
            Event::Comments {
                generation,
                key,
                token,
                result,
            } => self.on_comments(generation, key, token, result),
            Event::Imported { result, revision } => self.on_imported(*result, revision),
            Event::ImportMerged {
                library,
                counts,
                revision,
            } => self.on_import_merged(*library, counts, revision),
            Event::Rating { id, result } => self.on_rating(id, result),
            Event::RateFailed {
                id,
                previous,
                error,
            } => self.on_rate_failed(id, previous, error),
            Event::RateSucceeded { id, rating } => self.on_rate_succeeded(id, rating),
            Event::SaveTargets { id, result } => self.on_save_targets(id, result),
            Event::SaveFailed {
                id,
                playlist,
                saved,
                error,
            } => self.on_save_failed(id, playlist, saved, error),
            Event::SaveSucceeded {
                id,
                playlist,
                saved,
            } => self.on_save_succeeded(id, playlist, saved),
            Event::SigningIn => self.state.account = AccountState::SigningIn,
            Event::AccountAdded(account) => {
                self.state.keep_account(account);
                self.save_library();
            }
            Event::AccountRemoved(id) => {
                if self.state.account_removed(id) {
                    self.save_library();
                }
            }
            Event::AccountRemovalFailed(id, message) => {
                self.state.account_removal_failed(id, message);
            }
            Event::SignedIn(id) => self.on_signed_in(id),
            Event::SignInFailed(error) => {
                self.on_signed_out();
                self.state.account = AccountState::Failed(error);
            }
            Event::PlaybackCookies { account, browser } => {
                if self.state.account == AccountState::SignedIn(account) {
                    self.set_playback_cookies(Some(browser));
                }
            }
            Event::SignInWindowClosed { browser, result } => {
                self.sign_in_window_closed(browser, result);
            }
            Event::SessionExpired(error) => {
                let expired = self
                    .state
                    .switching_account
                    .or(self.state.library.active_account);
                self.on_signed_out();
                self.state.expired_account = expired;
                self.state.account =
                    AccountState::Failed(format!("{error} Sign in again to see your account."));
            }
            Event::SessionUnavailable { id, error } => {
                self.on_session_unavailable(id, error);
            }
            Event::SignedOut => self.on_signed_out(),
            Event::CheckAlerts => self.check_alerts(),
            Event::ThumbnailCancelled(url) => images::cancelled(&url),
            Event::Thumbnail { url, result } => {
                images::completed(self.backend.context(), &url, result);
            }
            Event::DeArrowThumbnail {
                url,
                consent,
                result,
            } => {
                if consent.is_current() && self.state.settings.dearrow_thumbnails {
                    images::completed(self.backend.context(), &url, result);
                }
            }
            Event::Suggestions { query, items } => {
                if query == self.state.query.trim() {
                    self.state.suggestions = items;
                    self.state.suggestion_cursor = None;
                }
            }
            Event::StreamsFound { id, result } => self.streams_found(&id, result),
            Event::SignedInStreams { id, result } => self.account_streams_found(&id, result),
            Event::NextShorts { after, shorts } => self.on_next_shorts(&after, shorts),
            Event::Segments { id, segments } => {
                if self.state.accept_segments(&id, segments) {
                    self.with_player(|player| player.set_muted(false));
                }
            }
            Event::DeArrow {
                video_id,
                consent,
                branding,
            } => {
                self.complete_dearrow(video_id, branding, consent);
            }
            Event::Notice(notice) => self.state.notice = Some(notice),
            Event::BrowserProfiles { browsers, profiles } => {
                let pick_default = self.state.browsers.is_empty()
                    || !browsers.contains(&self.state.browser.as_str());
                if pick_default && let Some(&first) = browsers.first() {
                    self.state.browser = first.to_owned();
                }
                self.state.browsers = browsers;
                self.state.browser_profiles = profiles;
            }
            Event::Download(event) => self.handle_download_event(event),
            Event::DownloadTools(tools) => self.state.download_tools = Some(tools),
            Event::DownloadFolderPicked(folder) => {
                self.state.settings.downloads.folder = Some(folder);
                self.save_settings();
            }
        }
    }
}
