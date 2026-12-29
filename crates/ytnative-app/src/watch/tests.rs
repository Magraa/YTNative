use super::buffer::{BufferStep, stream_limits};
use super::fallback::Shortcut;
use super::open::visible_videos;
use super::requests::{PLAYBACK_PROBE_TIMEOUT, playback_was_limited};
use super::*;
use ytnative_storage::settings::PlaybackBuffer;
use ytnative_youtube::backoff::RequestIntent;

#[test]
fn bitrate_headroom_respects_both_mode_caps() {
    assert_eq!(stream_limits(PlaybackBuffer::Standard, 720, None), (20, 6));
    assert_eq!(
        stream_limits(PlaybackBuffer::Standard, 1080, Some(8_388_608.)),
        (75, 8)
    );
    assert_eq!(
        stream_limits(PlaybackBuffer::Compact, 2160, Some(80_000_000.)),
        (50, 20)
    );
    assert_eq!(
        stream_limits(PlaybackBuffer::Standard, 2160, Some(80_000_000.)),
        (150, 24)
    );
}

#[test]
fn a_stall_keeps_the_selected_limits_until_playback_recovers() {
    let start = Instant::now();
    let at = |secs| start + Duration::from_secs(secs);
    let mut policy = BufferPolicy::default();
    // Opening buffers before any limit is adapted: nothing to restore.
    assert_eq!(policy.step(true, at(0)), BufferStep::Keep);
    assert_eq!(policy.step(false, at(1)), BufferStep::Sample);
    policy.limits = Some((20, 6));
    assert_eq!(policy.step(false, at(5)), BufferStep::Keep);
    assert_eq!(policy.step(false, at(11)), BufferStep::Sample);
    // A stall, or a seek past the buffer, restores the selected limits once.
    assert_eq!(policy.step(true, at(20)), BufferStep::Restore);
    assert_eq!(policy.step(true, at(25)), BufferStep::Keep);
    // A minute counts from the last buffering, then adaptation resumes.
    assert_eq!(policy.step(false, at(84)), BufferStep::Keep);
    assert_eq!(policy.step(false, at(85)), BufferStep::Sample);
}

#[test]
fn a_video_opened_from_a_playlist_plays_that_playlist_with_its_continuation() {
    let rows: Vec<Video> = (1..=3)
        .map(|n| Video::from_id(format!("0000000000{n}")))
        .collect();
    let mut state = State {
        view: View::Playlist,
        page: Some(Page::Playlist {
            id: "PLsynthetic".into(),
            name: "Synthetic".into(),
        }),
        page_videos: Listing::Ready(rows.clone()),
        page_more: Some(ytnative_youtube::innertube::More {
            ctoken: "more".into(),
            endpoint: ytnative_youtube::innertube::ContinuationEndpoint::Search,
            visitor_data: None,
            authenticated: false,
            ours: false,
            owner: None,
        }),
        playing_more_state: Fetch::Failed("old".into()),
        ..State::default()
    };
    state.play_from_list(&rows[0]);
    assert_eq!(state.playing_playlist.as_deref(), Some("PLsynthetic"));
    assert_eq!(
        state.playing_more.as_ref().map(|more| more.ctoken.as_str()),
        Some("more")
    );
    assert!(matches!(state.playing_more_state, Fetch::Idle));
    assert_eq!(state.up_next, rows);

    // The same rows on a channel page are not a playlist to continue.
    state.view = View::Channel;
    state.play_from_list(&rows[0]);
    assert_eq!(state.playing_playlist, None);
    assert!(state.playing_more.is_none());
    assert_eq!(state.up_next, rows);
}

#[test]
fn watching_a_video_takes_it_out_of_the_queue_and_forgets_the_last_ones_state() {
    let mut state = State {
        queue: vec![
            Video::from_id("00000000001".into()),
            Video::from_id("00000000002".into()),
        ],
        playback_loop: true,
        mini_closed: true,
        watch_scroll_to_video: false,
        ..State::default()
    };
    state.segments_loaded = true;
    state.skipped.insert(0);
    state.start_watching("00000000001");
    assert_eq!(
        state
            .queue
            .iter()
            .map(|video| video.id.as_str())
            .collect::<Vec<_>>(),
        ["00000000002"]
    );
    assert!(!state.playback_loop);
    assert!(!state.mini_closed);
    assert!(state.watch_scroll_to_video);
    assert!(!state.segments_loaded);
    assert!(state.skipped.is_empty());
    assert!(state.autoplay.is_none());
}

#[test]
fn playback_probe_timeout_cancels_its_load_without_resolving_a_newer_probe() {
    use ytnative_youtube::backoff::{RequestGate, RequestIntent, Status};

    let ctx = egui::Context::default();
    let mut player = Mpv::new(&ctx, 1080, 0.0, Vec::new()).unwrap();
    let gate = RequestGate::default();
    gate.begin(RequestIntent::Background).unwrap().limited(None);
    let pause = gate.status();
    let Status::PausedUntil(now) = pause else {
        panic!("expected pause")
    };
    let start_probe = |load, now| {
        let permit = gate.begin_at(RequestIntent::UserInitiated, now).unwrap();
        Some(PlaybackRequest::new(load, permit, now, &ctx))
    };
    let stale = player.load_id();
    let mut first = start_probe(stale, now);
    let deadline = now + PLAYBACK_PROBE_TIMEOUT;
    assert!(!PlaybackRequest::cancel_if_expired(
        &mut first,
        &mut player,
        now
    ));
    assert!(PlaybackRequest::cancel_if_expired(
        &mut first,
        &mut player,
        deadline
    ));
    assert_ne!(player.load_id(), stale);
    assert_eq!(gate.status(), pause);

    let current = player.load_id();
    let mut second = start_probe(current, deadline);
    second.as_mut().unwrap().loaded(stale);
    assert!(matches!(gate.status(), Status::Probing { .. }));
    second.as_mut().unwrap().loaded(current);
    assert_eq!(gate.status(), Status::Ready);
    assert!(!PlaybackRequest::cancel_if_expired(
        &mut second,
        &mut player,
        deadline + PLAYBACK_PROBE_TIMEOUT
    ));
}

#[test]
fn expired_cached_stream_retries_under_the_same_probe() {
    use ytnative_youtube::backoff::{RequestGate, Status};

    let ctx = egui::Context::default();
    let gate = RequestGate::default();
    gate.begin(RequestIntent::Background).unwrap().limited(None);
    let Status::PausedUntil(now) = gate.status() else {
        panic!("expected pause");
    };
    let permit = gate.begin_at(RequestIntent::UserInitiated, now).unwrap();
    let mut player = Mpv::new(&ctx, 1080, 0.0, Vec::new()).unwrap();
    let cached = player.load_id();
    let mut request = PlaybackRequest::new(cached, permit, now, &ctx);
    DirectFallback {
        load: cached,
        start: Some(12.0),
        paused: true,
        shortcut: Shortcut::Known,
        again: false,
    }
    .retry(
        &mut player,
        "memory://synthetic",
        &mut request,
        mpv::Failure::Loading,
        None,
    )
    .unwrap();
    assert!(!request.after_quick);

    assert!(gate.begin_at(RequestIntent::UserInitiated, now).is_err());
    request.loaded(cached);
    assert!(matches!(gate.status(), Status::Probing { .. }));
    request.loaded(player.load_id());
    assert_eq!(gate.status(), Status::Ready);
}

#[test]
fn a_quick_lookup_falls_back_once_to_the_complete_one() {
    use ytnative_youtube::backoff::RequestGate;

    let ctx = egui::Context::default();
    let permit = RequestGate::default()
        .begin(RequestIntent::UserInitiated)
        .unwrap();
    let mut player = Mpv::new(&ctx, 1080, 0.0, Vec::new()).unwrap();
    let url = "memory://synthetic";
    player.set_quick_lookup(Some(ytdlp::QUICK_EXTRACTOR_ARGS));
    let fallback = DirectFallback::look_up(&mut player, url, Some(3.0), false, false)
        .unwrap()
        .expect("a quick lookup can fall back");
    assert_eq!(fallback.shortcut, Shortcut::Quick);
    assert_eq!(fallback.load, player.load_id());

    // The complete lookup meets these the same way; the others are worth it.
    for failure in [
        mpv::Failure::BotCheck,
        mpv::Failure::RateLimited,
        mpv::Failure::AgeRestricted,
        mpv::Failure::YtdlMissing,
    ] {
        assert!(!fallback.can_help(failure), "{failure:?}");
    }
    for failure in [
        mpv::Failure::YtdlFailed,
        mpv::Failure::Unavailable,
        mpv::Failure::Forbidden,
        mpv::Failure::Loading,
    ] {
        assert!(fallback.can_help(failure), "{failure:?}");
    }

    let mut request = PlaybackRequest::new(fallback.load, permit, Instant::now(), &ctx);
    let quick = Some(ytdlp::QUICK_EXTRACTOR_ARGS);
    let failure = mpv::Failure::YtdlFailed;
    let nothing = fallback.retry(&mut player, url, &mut request, failure, quick);
    assert!(nothing.unwrap().is_none(), "the complete one is the last");
    assert!(request.after_quick);
    assert_eq!(request.load, player.load_id());
    assert!(!player.uses_quick_lookup());
    assert!(
        DirectFallback::look_up(&mut player, url, None, false, false)
            .unwrap()
            .is_none(),
        "a complete lookup has nothing to fall back on"
    );
}

#[test]
fn refused_streams_are_looked_up_quickly_before_completely() {
    use ytnative_youtube::backoff::RequestGate;

    let ctx = egui::Context::default();
    let permit = RequestGate::default()
        .begin(RequestIntent::UserInitiated)
        .unwrap();
    let mut player = Mpv::new(&ctx, 1080, 0.0, Vec::new()).unwrap();
    let mut request = PlaybackRequest::new(player.load_id(), permit, Instant::now(), &ctx);
    let url = "memory://synthetic";
    let quick = Some(ytdlp::QUICK_EXTRACTOR_ARGS);
    // Looked up ahead, or by a quick lookup of its own.
    for shortcut in [Shortcut::Known, Shortcut::Quick] {
        let refused = DirectFallback {
            load: player.load_id(),
            start: Some(5.0),
            paused: true,
            shortcut,
            again: false,
        };
        let failure = mpv::Failure::Loading;
        let next = refused
            .retry(&mut player, url, &mut request, failure, quick)
            .unwrap()
            .expect("the complete lookup is left");
        assert!(player.uses_quick_lookup() && !request.after_quick);
        assert_eq!(next.shortcut, Shortcut::Quick);
        assert_eq!((next.start, next.paused), (Some(5.0), true));
        assert_eq!(next.load, request.load);

        let last = next.retry(&mut player, url, &mut request, failure, quick);
        assert!(last.unwrap().is_none(), "only twice the quick way");
        assert!(!player.uses_quick_lookup() && request.after_quick);
    }
}

#[test]
fn age_restriction_completes_the_probe_and_carries_the_original_intent() {
    use ytnative_youtube::backoff::{RequestGate, Status};

    let ctx = egui::Context::default();
    let gate = RequestGate::default();
    gate.begin(RequestIntent::Background).unwrap().limited(None);
    let Status::PausedUntil(now) = gate.status() else {
        panic!("expected pause")
    };
    let probe = gate.begin_at(RequestIntent::UserInitiated, now).unwrap();
    let request = PlaybackRequest::new(mpv::LoadId::default(), probe, now, &ctx);
    let fallback_intent = request.failed(mpv::Failure::AgeRestricted);
    assert_eq!(fallback_intent, RequestIntent::UserInitiated);
    assert_eq!(gate.status(), Status::Ready);
    assert!(!gate.begin_at(fallback_intent, now).unwrap().is_probe());
    let background = gate.begin_at(RequestIntent::Background, now).unwrap();
    let request = PlaybackRequest::new(mpv::LoadId::default(), background, now, &ctx);
    assert_eq!(
        request.failed(mpv::Failure::AgeRestricted),
        RequestIntent::Background
    );
}

#[test]
fn only_manual_mute_follows_playback_to_the_next_tab() {
    let mut state = State {
        sponsor_muted: Some(0),
        ..State::default()
    };
    assert!(!state.carried_mute(true));
    state.sponsor_muted = None;
    assert!(state.carried_mute(true));
    assert!(!state.carried_mute(false));
}

#[test]
fn mpv_bot_check_and_429_are_connection_limits_not_generic_playback_failures() {
    assert!(playback_was_limited(mpv::Failure::BotCheck));
    assert!(playback_was_limited(mpv::Failure::RateLimited));
    assert!(!playback_was_limited(mpv::Failure::Forbidden));
    assert!(!playback_was_limited(mpv::Failure::AgeRestricted));
    assert!(!playback_was_limited(mpv::Failure::YtdlFailed));
}

#[test]
fn advancing_from_the_home_shorts_shelf_skips_filtered_shorts() {
    let short = |id: &str| Video {
        short: true,
        ..Video::from_id(id.into())
    };
    let first = short("first000001");
    let hidden = short("hidden00001");
    let watched = short("watched0001");
    let channel = Channel {
        id: "UC_blocked".into(),
        name: "Blocked".into(),
        avatar: None,
    };
    let blocked = Video {
        channel_id: Some(channel.id.clone()),
        ..short("blocked0001")
    };
    let next = short("next0000001");
    let mut state = State {
        view: View::Home,
        shorts: Listing::Ready(vec![
            first.clone(),
            hidden.clone(),
            blocked,
            watched.clone(),
            next.clone(),
        ]),
        ..State::default()
    };
    assert!(state.library.hide_video(hidden.id));
    assert!(state.library.block_channel(channel));
    state.library.record_watch(watched, 1);
    state.settings.hide_watched = true;

    let up_next = visible_videos(&state, &first);
    state.up_next = up_next;
    state.watching = Some(first.clone());
    assert_eq!(state.next_video(), Some(&next));
}

#[test]
fn a_short_found_by_a_search_is_followed_by_shorts_and_a_video_by_videos() {
    let video = |id: &str, short| Video {
        short,
        ..Video::from_id(id.into())
    };
    let (a, b) = (video("video000001", false), video("video000002", false));
    let (s, t) = (video("short000001", true), video("short000002", true));
    let state = State {
        view: View::Results,
        results: Listing::Ready(vec![a.clone(), s.clone(), t.clone(), b.clone()]),
        ..State::default()
    };
    assert_eq!(visible_videos(&state, &s), [s.clone(), t]);
    assert_eq!(visible_videos(&state, &a), [a.clone(), b]);
}

/// Up next keeps a copy of For you: left behind, it went on playing the
/// account's videos, and each one entered the profile's history.
#[test]
fn up_next_does_not_go_on_with_the_source_for_you_left() {
    use ytnative_core::model::FeedFilter;

    let [a, b, c] =
        ["aaaaaaaaaaa", "bbbbbbbbbbb", "ccccccccccc"].map(|id| Video::from_id(id.to_owned()));
    let list = vec![a.clone(), b.clone(), c.clone()];
    for prefer_local in [true, false] {
        for filter in [FeedFilter::ForYou, FeedFilter::All] {
            let mut state = State {
                account: crate::AccountState::SignedIn(1),
                view: View::Home,
                feed_filter: filter,
                feed: Listing::Ready(list.clone()),
                for_you: Listing::Ready(list.clone()),
                ..State::default()
            };
            state.settings.recommendations.prefer_local = !prefer_local;
            // One video waits in its tab while another from the same list plays.
            state.video_tabs.open(a.clone());
            state.play_from_list(&a);
            let playing = state.take_playing_context();
            state.video_tabs.stash(
                &a.id,
                TabSnapshot {
                    playing,
                    ..TabSnapshot::default()
                },
            );
            state.video_tabs.add(b.clone());
            state.play_from_list(&b);
            state.watching = Some(b.clone());
            state.autoplay = Some((c.clone(), Instant::now()));
            assert_eq!(state.next_video(), Some(&c));

            // Tuning the same source changes nothing that plays.
            let mut next = state.settings.recommendations.clone();
            next.muted = "promo".into();
            assert!(!state.use_recommendations(next.clone(), &mut HashMap::new()));
            assert_eq!(state.up_next, list);

            next.prefer_local = prefer_local;
            assert!(state.use_recommendations(next, &mut HashMap::new()));
            // The subscriptions' videos are nobody's recommendations.
            let kept = filter == FeedFilter::All;
            assert_eq!(state.next_video().is_some(), kept);
            assert_eq!(state.autoplay.is_some(), kept);
            let waiting = state.video_tabs.take_context(&a.id).unwrap();
            assert_eq!(waiting.playing.up_next.is_empty(), !kept);
            state.give_playing_context(waiting.playing);
            assert_eq!(state.up_next.is_empty(), !kept);
        }
    }
}

#[test]
fn a_tab_keeps_its_list_and_stopping_forgets_the_last_one() {
    let a = Video::from_id("aaaaaaaaaaa".into());
    let b = Video::from_id("bbbbbbbbbbb".into());
    let mut state = State {
        watching: Some(a.clone()),
        up_next: vec![a.clone(), b.clone()],
        playing_playlist: Some("PLfirst".into()),
        playing_waiting: Some(PlaylistAdvance::Autoplay),
        ..State::default()
    };
    let context = state.take_playing_context();
    assert!(state.up_next.is_empty() && state.playing_playlist.is_none());
    state.give_playing_context(context);
    assert_eq!(state.up_next, vec![a.clone(), b]);
    assert_eq!(state.playing_playlist.as_deref(), Some("PLfirst"));
    assert_eq!(state.playing_waiting, None);

    state.player_error = Some("failed".into());
    state.forget_playback();
    assert!(state.watching.is_none());
    assert!(state.up_next.is_empty());
    assert!(state.playing_playlist.is_none() && state.playing_more.is_none());
    assert!(state.player_error.is_none());
    // With nothing playing and no queue, the media keys find nothing.
    assert!(state.next_video().is_none());
}

#[test]
fn interruption_feedback_does_not_recommend_an_extractor_update() {
    let message = failure_message(mpv::Failure::Interrupted);
    assert!(message.contains("after the video loaded"));
    assert!(message.contains("did not identify the cause"));
    assert!(!message.contains("yt-dlp"));
    assert!(failure_message(mpv::Failure::Forbidden).contains("HTTP 403"));
    assert!(failure_message(mpv::Failure::Extraction).contains("updating yt-dlp"));
    assert!(failure_message(mpv::Failure::BotCheck).contains("not a bot"));
    assert!(failure_message(mpv::Failure::BotCheck).contains("Sign in to your account"));
}

fn comment(id: &str) -> CommentRow {
    CommentRow {
        id: id.into(),
        author: None,
        author_id: None,
        author_avatar: None,
        text: Vec::new(),
        image: None,
        published: String::new(),
        likes: None,
        replies: 0,
        replies_token: None,
        pinned: false,
        by_owner: false,
        hearted: false,
    }
}

#[test]
fn a_failed_alert_check_can_be_tried_again() {
    let mut state = State {
        alerts_checking: true,
        ..State::default()
    };
    state.alerts_failed("offline".into());
    assert!(!state.alerts_checking);
    assert!(state.notice.unwrap().contains("offline"));
}

#[test]
fn watch_snapshot_bounds_comments_drops_loading_replies_and_restores_ui_state() {
    let mut state = State::default();
    state.settings.sponsorblock = true;
    state.details = Fetch::Ready(Details {
        id: "vid00000001".into(),
        title: "Saved Tab".into(),
        ..Details::default()
    });
    let rows: Vec<CommentRow> = (0..(TAB_STASH_COMMENTS_MAX + 25))
        .map(|i| comment(&format!("c{i}")))
        .collect();
    state.comments = Fetch::Ready(rows);
    state.comments_next = Some("tail-token".into());
    state
        .replies
        .insert("c0".into(), Fetch::Ready(vec![comment("r0")]));
    state.replies.insert("c1".into(), Fetch::Loading);
    state.replies.insert(
        format!("c{}", TAB_STASH_COMMENTS_MAX + 5),
        Fetch::Ready(vec![comment("r_tail")]),
    );
    state.comments_open.insert("c0".into());
    state
        .comments_open
        .insert(format!("c{}", TAB_STASH_COMMENTS_MAX + 5));
    state.description_open = true;
    state.segments = vec![Segment {
        start: 10.0,
        end: 25.0,
        category: "sponsor".into(),
        action: SegmentAction::Skip,
    }];
    state.skipped.insert(0);
    state.segments_loaded = true;
    state.resolutions = vec![Resolution::from_size(1920, 1080, 60)];
    state.watch_scroll_offset = 420.0;

    let snapshot = state.take_watch_snapshot();
    assert_eq!(
        snapshot.comments.as_ref().map(Vec::len),
        Some(TAB_STASH_COMMENTS_MAX)
    );
    assert_eq!(snapshot.comments_next, None);
    assert!(snapshot.replies.contains_key("c0"));
    assert!(!snapshot.replies.contains_key("c1"));
    assert!(
        !snapshot
            .replies
            .contains_key(&format!("c{}", TAB_STASH_COMMENTS_MAX + 5))
    );
    assert_eq!(snapshot.comments_open.len(), 1);
    assert!(snapshot.comments_open.contains("c0"));

    let mut restored_state = State::default();
    restored_state.settings.sponsorblock = true;
    let restored = restored_state.restore_watch_snapshot(snapshot);
    assert!(restored.details && restored.comments && restored.segments);
    assert!(restored_state.description_open);
    assert_eq!(restored_state.watch_restore_scroll, Some(420.0));
    assert!(!restored_state.watch_scroll_to_video);
    assert_eq!(restored_state.segments.len(), 1);
    assert_eq!(restored_state.resolutions.len(), 1);
}

#[test]
fn a_video_opens_as_the_profile_has_it_and_a_tab_as_it_was_left() {
    let mut state = State::default();
    let left = |audio_only| PlaybackSnapshot {
        audio_only,
        ..PlaybackSnapshot::default()
    };
    for always in [false, true] {
        state.library.always_audio_only = always;
        // Shift+A is for the video playing, not for the next one.
        state.audio_only = !always;
        assert_eq!(state.opens_audio_only(None), always);
        assert!(state.opens_audio_only(Some(&left(true))));
        assert!(!state.opens_audio_only(Some(&left(false))));
    }
}

#[test]
fn streams_looked_up_ahead_serve_both_modes() {
    let streams = ytdlp::StreamUrls {
        primary_url: "https://video.example.invalid/picture".into(),
        audio_url: Some("https://video.example.invalid/sound".into()),
        user_agent: None,
        request_size: None,
        expires_at: 2_000_000_000,
    };
    let quality = Quality::Max(1080);
    let picture = CachedStreams::looked_up(streams.clone(), quality, false);
    assert_eq!(picture.streams, streams);
    assert!(picture.matches(quality, false, 1_999_999_000));
    let sound = CachedStreams::looked_up(streams, quality, true);
    assert_eq!(
        sound.streams.primary_url,
        "https://video.example.invalid/sound"
    );
    assert_eq!(sound.streams.audio_url, None);
    assert!(sound.matches(quality, true, 1_999_999_000));
    assert!(!sound.matches(quality, false, 1_999_999_000));
}

#[test]
fn tab_snapshot_account_clear_keeps_local_playback_state() {
    let mut snapshot = TabSnapshot {
        playing: PlayingContext {
            up_next: vec![Video::from_id("vid00000002".into())],
            recommended: true,
            playlist: Some("PLprivate".into()),
            more: None,
        },
        playback: PlaybackSnapshot {
            position: Some(12.5),
            paused: true,
            audio_only: true,
            manual_speed: Some(1.5),
        },
        watch: WatchSnapshot {
            details: Some(Details::default()),
            comments: Some(vec![comment("c0")]),
            comments_next: Some("tok".into()),
            comments_visitor_data: Some("vd".into()),
            scroll_offset: 300.0,
            ..WatchSnapshot::default()
        },
        cached_streams: Some(CachedStreams {
            streams: ytdlp::StreamUrls {
                primary_url: "https://rr1.example.invalid/video?expire=2000000000".into(),
                audio_url: None,
                user_agent: None,
                request_size: None,
                expires_at: 2_000_000_000,
            },
            quality: Quality::Max(1080),
            audio_only: false,
        }),
    };
    let cached = snapshot.cached_streams.as_ref().unwrap();
    assert!(cached.matches(Quality::Max(1080), false, 1_999_999_000));
    assert!(!cached.matches(Quality::Max(720), false, 1_999_999_000));
    assert!(!cached.matches(Quality::Max(1080), true, 1_999_999_000));
    assert!(!cached.matches(Quality::Max(1080), false, 1_999_999_950));

    snapshot.clear_account_data();
    assert!(snapshot.playing.up_next.is_empty());
    assert!(snapshot.playing.playlist.is_none());
    assert!(snapshot.watch.details.is_none());
    assert!(snapshot.watch.comments.is_none());
    assert!(snapshot.watch.comments_next.is_none());
    assert!(snapshot.watch.comments_visitor_data.is_none());
    assert!(snapshot.cached_streams.is_none());
    assert_eq!(snapshot.playback.position, Some(12.5));
    assert!(snapshot.playback.paused);
    assert!(snapshot.playback.audio_only);
    assert_eq!(snapshot.playback.manual_speed, Some(1.5));
    assert_eq!(snapshot.watch.scroll_offset, 300.0);
}

mod bot_check;
mod panes;
