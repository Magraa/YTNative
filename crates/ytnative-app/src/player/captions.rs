//! Captions. A stream that came without any gets YouTube's own beside it,
//! fetched once it plays, so that turning them on, off or to another language
//! never opens the video again. A video looked up completely keeps the
//! captions yt-dlp gave the player.

use std::sync::Arc;

use super::*;
use ytnative_youtube::captions::CaptionTrack;

/// The captions fetched beside the video being watched.
#[derive(Clone, Debug, Default)]
pub struct Captions {
    /// What the video offers, once asked for.
    pub tracks: Fetch<Vec<CaptionTrack>>,
    /// To be shown as soon as it is here.
    wanted: Option<Wanted>,
    /// The track whose text is being fetched, by its id.
    fetching: Option<String>,
    /// The track handed to the player, by its id, until the player has it.
    adding: Option<String>,
    /// The texts fetched, by track: a stream opened again for another
    /// quality gets them back.
    texts: Vec<(String, Arc<str>)>,
    /// The language and title shown last, to turn back on.
    last: Option<(String, String)>,
}

#[derive(Clone, Debug, PartialEq)]
struct Wanted {
    choice: Choice,
    /// The user just asked, and is told what comes of it.
    asked: bool,
}

#[derive(Clone, Debug, PartialEq)]
enum Choice {
    /// The language kept from an earlier video, and no other.
    Kept(String),
    /// The first of these languages the video has, or else its first track.
    Any(Vec<String>),
    /// A track, by its id.
    Track(String),
}

/// What a change of [`Captions`] asks of the application.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum CaptionStep {
    /// Nothing, or something already asked for.
    Wait,
    LoadTracks,
    LoadText(CaptionTrack),
    Show {
        track: CaptionTrack,
        text: Arc<str>,
        asked: bool,
    },
    /// The video has none that fit.
    Missing {
        asked: bool,
    },
    Failed {
        asked: bool,
    },
}

impl Captions {
    /// Whether captions were asked for and are on their way.
    pub fn loading(&self) -> bool {
        self.wanted.is_some()
    }

    fn want(&mut self, choice: Choice, asked: bool) -> CaptionStep {
        self.wanted = Some(Wanted { choice, asked });
        self.next()
    }

    /// Asks for the list alone, for the menu.
    pub(crate) fn list(&mut self) -> CaptionStep {
        match self.tracks {
            Fetch::Loading | Fetch::Ready(_) => CaptionStep::Wait,
            Fetch::Idle | Fetch::Failed(_) => {
                self.tracks = Fetch::Loading;
                CaptionStep::LoadTracks
            }
        }
    }

    /// The next step towards what is wanted.
    fn next(&mut self) -> CaptionStep {
        let Some(wanted) = &self.wanted else {
            return CaptionStep::Wait;
        };
        let asked = wanted.asked;
        let Some(tracks) = self.tracks.ready() else {
            return self.list();
        };
        let track = match &wanted.choice {
            Choice::Kept(language) => pick_track(tracks, language),
            Choice::Any(languages) => languages
                .iter()
                .find_map(|language| pick_track(tracks, language))
                .or(tracks.first()),
            Choice::Track(id) => tracks.iter().find(|track| track.id == *id),
        };
        let Some(track) = track.cloned() else {
            self.wanted = None;
            return CaptionStep::Missing { asked };
        };
        if let Some((_, text)) = self.texts.iter().find(|(id, _)| *id == track.id) {
            let text = Arc::clone(text);
            return CaptionStep::Show { track, text, asked };
        }
        if self.fetching.as_deref() == Some(track.id.as_str()) {
            return CaptionStep::Wait;
        }
        self.fetching = Some(track.id.clone());
        CaptionStep::LoadText(track)
    }

    pub(crate) fn tracks_found(
        &mut self,
        result: Result<Vec<CaptionTrack>, String>,
    ) -> CaptionStep {
        match result {
            Ok(tracks) => {
                self.tracks = Fetch::Ready(tracks);
                self.next()
            }
            Err(error) => {
                self.tracks = Fetch::Failed(error);
                self.gave_up()
            }
        }
    }

    pub(crate) fn text_found(&mut self, id: &str, result: Result<Arc<str>, String>) -> CaptionStep {
        // Another track may be wanted since, and be on its way.
        let expected = self.fetching.take_if(|fetching| fetching == id).is_some();
        match result {
            Ok(text) => {
                self.texts.retain(|(kept, _)| kept != id);
                self.texts.push((id.to_owned(), text));
                self.next()
            }
            Err(_) if expected => self.gave_up(),
            Err(_) => CaptionStep::Wait,
        }
    }

    fn gave_up(&mut self) -> CaptionStep {
        match self.wanted.take() {
            Some(Wanted { asked, .. }) => CaptionStep::Failed { asked },
            None => CaptionStep::Wait,
        }
    }

    /// A video has loaded, without what was added to the one before.
    fn loaded(&mut self) {
        self.adding = None;
    }

    /// Whether the player now has the track it was handed.
    fn added(&mut self, subtitles: &[mpv::Subtitle]) -> bool {
        let Some(adding) = &self.adding else {
            return false;
        };
        let tracks = self.tracks.ready().map(Vec::as_slice).unwrap_or_default();
        let there = tracks.iter().any(|track| {
            track.id == *adding && subtitles.iter().any(|subtitle| is_track(subtitle, track))
        });
        if there {
            self.adding = None;
        }
        there
    }

    /// `track` is on the screen.
    fn shown(&mut self, track: &CaptionTrack) {
        self.wanted = None;
        self.last = Some((track.lang.clone(), track.lang_name.clone()));
    }

    /// The track shown last, which a stream opened again lost.
    fn last_track(&self) -> Option<&CaptionTrack> {
        let (lang, name) = self.last.as_ref()?;
        self.tracks
            .ready()?
            .iter()
            .find(|track| track.lang == *lang && track.lang_name == *name)
    }

    /// Whether YouTube refused the list: only the complete lookup is left.
    pub(crate) fn unavailable(&self) -> bool {
        matches!(self.tracks, Fetch::Failed(_))
    }
}

/// The track to show for `language`: the uploader's own first, then the
/// automatic one, then a translation, as [`pick_subtitle`] does.
fn pick_track<'a>(tracks: &'a [CaptionTrack], language: &str) -> Option<&'a CaptionTrack> {
    let base = base_language(language);
    tracks
        .iter()
        .filter(|track| base_language(&track.lang) == base)
        .min_by_key(|track| (track.translated, track.auto_generated))
}

/// Whether the player's captions `subtitle` are YouTube's `track`.
pub fn is_track(subtitle: &mpv::Subtitle, track: &CaptionTrack) -> bool {
    subtitle.lang == track.lang && subtitle.title == track.lang_name
}

/// Whether the video plays without captions of its own, so that they are
/// fetched beside it. A saved file has the ones saved with it.
pub fn fetches_captions(state: &State, status: &mpv::Status) -> bool {
    status.direct_stream && !status.idle && !state.playing_local
}

impl App {
    /// A video has loaded: the captions kept come with it, or beside it.
    pub(crate) fn captions_after_load(&mut self) {
        let Some(status) = self.player.as_ref().map(Mpv::status) else {
            return;
        };
        let fetches = fetches_captions(&self.state, status);
        self.state.captions.loaded();
        self.captions_pending = !fetches && self.state.settings.captions.is_some();
        if fetches {
            self.fetch_kept_captions();
        }
    }

    /// Gives a player that was already playing in the background what the
    /// setting says now.
    pub(crate) fn captions_after_return(&mut self) {
        let Some(status) = self.player.as_ref().map(Mpv::status) else {
            return;
        };
        let shown = status.subtitles.iter().any(|subtitle| subtitle.selected);
        match (shown, self.state.settings.captions.is_some()) {
            (true, false) => self.with_player(|player| player.set_subtitle(None)),
            (false, true) => self.captions_after_load(),
            _ => {}
        }
    }

    fn fetch_kept_captions(&mut self) {
        // The picture has nowhere to show them.
        if self.state.audio_only {
            return;
        }
        let captions = &mut self.state.captions;
        let step = if captions.loading() {
            captions.next()
        } else if let Some(language) = &self.state.settings.captions {
            let choice = captions.last_track().map_or_else(
                || Choice::Kept(language.clone()),
                |track| Choice::Track(track.id.clone()),
            );
            captions.want(choice, false)
        } else {
            CaptionStep::Wait
        };
        self.captions_step(step);
    }

    pub(crate) fn caption_tracks_found(
        &mut self,
        id: &str,
        result: Result<Vec<CaptionTrack>, String>,
    ) {
        if self.is_watching(id) {
            let step = self.state.captions.tracks_found(result);
            self.captions_step(step);
        }
    }

    pub(crate) fn captions_found(
        &mut self,
        id: &str,
        track: &str,
        result: Result<Arc<str>, String>,
    ) {
        if self.is_watching(id) {
            let step = self.state.captions.text_found(track, result);
            self.captions_step(step);
        }
    }

    fn is_watching(&self, id: &str) -> bool {
        self.state
            .watching
            .as_ref()
            .is_some_and(|video| video.id == id)
    }

    /// The menu's list of captions.
    pub(crate) fn list_captions(&mut self) {
        let step = self.state.captions.list();
        self.captions_step(step);
    }

    fn captions_step(&mut self, step: CaptionStep) {
        let Some(id) = self.state.watching.as_ref().map(|video| video.id.clone()) else {
            return;
        };
        match step {
            CaptionStep::Wait => {}
            CaptionStep::LoadTracks => self.backend.send(Command::LoadCaptionTracks {
                id,
                languages: caption_languages(&self.state.settings),
            }),
            CaptionStep::LoadText(track) => {
                self.backend.send(Command::LoadCaptions { id, track });
            }
            CaptionStep::Show { track, text, asked } => self.show_captions(&track, &text, asked),
            CaptionStep::Missing { asked: true } => self.show_osd("No captions".to_owned()),
            CaptionStep::Missing { asked: false } => {}
            // The complete lookup is slower, and opens the video again, but
            // it may still have them.
            CaptionStep::Failed { asked: true }
                if !self.plays_with_account(self.state.watching_live()) =>
            {
                self.reload_playback(true);
            }
            CaptionStep::Failed { .. } => {
                self.show_osd("Captions could not be loaded".to_owned());
            }
        }
    }

    fn show_captions(&mut self, track: &CaptionTrack, text: &str, asked: bool) {
        let Some(player) = &mut self.player else {
            return;
        };
        // A stream being opened again takes them once it has loaded.
        if !player.has_loaded_file() {
            return;
        }
        let there = player
            .status()
            .subtitles
            .iter()
            .find(|subtitle| is_track(subtitle, track))
            .map(|subtitle| subtitle.id);
        let result = match there {
            Some(id) => player.set_subtitle(Some(id)),
            None if self.state.captions.adding.as_ref() == Some(&track.id) => return,
            None => player.add_subtitle(text, &track.lang_name, &track.lang),
        };
        if let Err(error) = result {
            log::warn!("mpv: {error}");
        } else if there.is_none() {
            // Shown when the player has read it, if still wanted then.
            self.state.captions.adding = Some(track.id.clone());
            return;
        }
        self.state.captions.shown(track);
        self.keep_captions(Some(base_language(&track.lang)));
        if asked {
            self.show_osd("Captions on".to_owned());
        }
    }

    /// Shows a captions track mpv has and keeps its language for the next
    /// videos, or turns captions off for them all.
    pub(crate) fn set_subtitle(&mut self, id: Option<i64>) {
        let shown = id.and_then(|id| {
            let status = self.player.as_ref()?.status();
            let subtitle = status.subtitles.iter().find(|subtitle| subtitle.id == id)?;
            Some((subtitle.lang.clone(), subtitle.title.clone()))
        });
        self.with_player(|player| player.set_subtitle(id));
        self.state.captions.wanted = None;
        self.show_osd(
            if shown.is_some() {
                "Captions on"
            } else {
                "Captions off"
            }
            .to_owned(),
        );
        self.keep_captions(shown.as_ref().map(|(lang, _)| base_language(lang)));
        if shown.is_some() {
            self.state.captions.last = shown;
        }
    }

    /// Shows one of the captions YouTube offers for a stream without any.
    pub(crate) fn set_caption_track(&mut self, id: String) {
        let step = self.state.captions.want(Choice::Track(id), true);
        self.captions_step(step);
    }

    /// The language the next videos start with, or none.
    fn keep_captions(&mut self, language: Option<String>) {
        if self.state.settings.captions == language {
            return;
        }
        self.state.settings.captions = language;
        self.save_settings();
        let languages = caption_languages(&self.state.settings);
        if let Some(player) = &mut self.player
            && let Err(error) = player.set_caption_languages(languages)
        {
            log::warn!("mpv: {error}");
        }
    }

    /// The setting: whether videos start with captions. It holds for the one
    /// playing too.
    pub(crate) fn set_captions(&mut self, on: bool) {
        let shown = self.captions_shown();
        if !on {
            if shown || self.state.captions.loading() {
                self.set_subtitle(None);
            }
            self.keep_captions(None);
            return;
        }
        if self.state.settings.captions.is_none() {
            let language = match &self.state.captions.last {
                Some((lang, _)) => base_language(lang),
                None => base_language(self.state.settings.language.code()),
            };
            self.keep_captions(Some(language));
        }
        let playing = self.player.as_ref().is_some_and(Mpv::has_loaded_file);
        if playing && !shown {
            self.captions_after_load();
        }
    }

    fn captions_shown(&self) -> bool {
        self.player.as_ref().is_some_and(|player| {
            let subtitles = &player.status().subtitles;
            subtitles.iter().any(|subtitle| subtitle.selected)
        })
    }

    /// `c` and the captions button: off when shown or on their way, else the
    /// track shown last, the kept language or the first track offered.
    pub(crate) fn toggle_captions(&mut self) {
        let Some(status) = self.player.as_ref().map(Mpv::status) else {
            return;
        };
        if self.captions_shown() || self.state.captions.loading() {
            self.set_subtitle(None);
        } else if status.subtitles.is_empty() && fetches_captions(&self.state, status) {
            let languages = caption_languages(&self.state.settings);
            let step = self.state.captions.want(Choice::Any(languages), true);
            if step != CaptionStep::Wait {
                self.show_osd("Loading captions…".to_owned());
            }
            self.captions_step(step);
        } else {
            self.enable_loaded_captions();
        }
    }

    /// Select an offered track, including after an explicit yt-dlp reload.
    pub(crate) fn enable_loaded_captions(&mut self) {
        self.captions_pending = false;
        let Some(status) = self.player.as_ref().map(Mpv::status) else {
            return;
        };
        let subtitles = &status.subtitles;
        let last = self.state.captions.last.as_ref().and_then(|(lang, title)| {
            subtitles
                .iter()
                .find(|subtitle| subtitle.lang == *lang && subtitle.title == *title)
                .map(|subtitle| subtitle.id)
        });
        let desktop = caption_languages(&self.state.settings)
            .iter()
            .find_map(|lang| pick_subtitle(subtitles, lang));
        let any = subtitles.first().map(|subtitle| subtitle.id);
        match last.or(desktop).or(any) {
            Some(id) => self.set_subtitle(Some(id)),
            None => self.show_osd("No captions".to_owned()),
        }
    }

    /// Each frame: captions reach the player a moment after the video.
    pub(crate) fn captions_tick(&mut self) {
        if self.captions_pending {
            self.pick_kept_captions();
        }
        if let Some(player) = &self.player
            && self.state.captions.added(&player.status().subtitles)
        {
            let step = self.state.captions.next();
            self.captions_step(step);
        }
    }

    /// Picks the kept language among the captions yt-dlp gave the player.
    fn pick_kept_captions(&mut self) {
        let Some(player) = &self.player else {
            return;
        };
        let subtitles = &player.status().subtitles;
        if subtitles.is_empty() {
            return;
        }
        self.captions_pending = false;
        let language = self.state.settings.captions.as_deref();
        let id = language.and_then(|language| pick_subtitle(subtitles, language));
        // None in that language: not whatever mpv chose instead.
        if let Err(error) = player.set_subtitle(id) {
            log::warn!("mpv: {error}");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn track(id: &str, lang: &str, name: &str) -> CaptionTrack {
        CaptionTrack {
            id: id.to_owned(),
            url: String::new(),
            lang: lang.to_owned(),
            lang_name: name.to_owned(),
            auto_generated: id.starts_with("a."),
            translatable: true,
            translated: id.contains('>'),
        }
    }

    fn offered() -> Vec<CaptionTrack> {
        vec![
            track("a.es", "es", "Spanish (auto-generated)"),
            track(".es", "es-419", "Spanish"),
            track(".es>en", "en", "English from Spanish"),
            track("a.en", "en", "English (auto-generated)"),
        ]
    }

    fn text(text: &str) -> Result<Arc<str>, String> {
        Ok(Arc::from(text))
    }

    #[test]
    fn a_language_takes_the_uploaders_then_the_automatic_then_a_translation() {
        let tracks = offered();
        assert_eq!(pick_track(&tracks, "es").unwrap().id, ".es");
        assert_eq!(pick_track(&tracks, "en").unwrap().id, "a.en");
        assert_eq!(pick_track(&tracks[..3], "en-GB").unwrap().id, ".es>en");
        assert_eq!(pick_track(&tracks, "ja"), None);
    }

    #[test]
    fn captions_load_once_and_come_back_without_another_request() {
        let mut captions = Captions::default();
        let any = || Choice::Any(vec!["pt".to_owned(), "es".to_owned()]);
        assert_eq!(captions.want(any(), true), CaptionStep::LoadTracks);
        assert!(captions.loading());
        // Asked again while they are on their way.
        assert_eq!(captions.want(any(), true), CaptionStep::Wait);
        let CaptionStep::LoadText(spanish) = captions.tracks_found(Ok(offered())) else {
            panic!("the text comes next");
        };
        assert_eq!(spanish.id, ".es");
        assert_eq!(captions.next(), CaptionStep::Wait);
        let shown = captions.text_found(".es", text("hola"));
        assert_eq!(
            shown,
            CaptionStep::Show {
                track: spanish.clone(),
                text: Arc::from("hola"),
                asked: true
            }
        );
        // The stream was opening again: it is still wanted when it loads.
        assert!(captions.loading());
        captions.shown(&spanish);
        assert!(!captions.loading());

        // Another quality: the same track, from memory.
        assert_eq!(captions.last_track(), Some(&spanish));
        let again = captions.want(Choice::Track(".es".to_owned()), false);
        assert!(matches!(again, CaptionStep::Show { asked: false, .. }));
    }

    #[test]
    fn captions_wait_until_the_player_has_read_them() {
        let mut captions = Captions {
            tracks: Fetch::Ready(offered()),
            ..Captions::default()
        };
        let read = [mpv::Subtitle {
            id: 1,
            lang: "es-419".to_owned(),
            title: "Spanish".to_owned(),
            selected: false,
        }];
        assert!(!captions.added(&read), "nothing was handed over");
        captions.adding = Some(".es".to_owned());
        assert!(!captions.added(&[]));
        assert!(captions.added(&read));
        assert!(!captions.added(&read), "once");
        // Another video loaded instead.
        captions.adding = Some(".es".to_owned());
        captions.loaded();
        assert!(!captions.added(&read));
    }

    #[test]
    fn turning_captions_off_before_they_arrive_keeps_them_off() {
        let mut captions = Captions::default();
        captions.want(Choice::Kept("es".to_owned()), true);
        captions.wanted = None;
        assert_eq!(captions.tracks_found(Ok(offered())), CaptionStep::Wait);

        captions.want(Choice::Kept("es".to_owned()), true);
        captions.wanted = None;
        assert_eq!(captions.text_found(".es", text("hola")), CaptionStep::Wait);
        // Nothing was lost: they show at once when turned on.
        assert!(matches!(
            captions.want(Choice::Kept("es".to_owned()), true),
            CaptionStep::Show { .. }
        ));
    }

    #[test]
    fn a_track_chosen_meanwhile_wins_over_the_one_on_its_way() {
        let mut captions = Captions {
            tracks: Fetch::Ready(offered()),
            ..Captions::default()
        };
        captions.want(Choice::Track(".es".to_owned()), true);
        let CaptionStep::LoadText(english) = captions.want(Choice::Track("a.en".to_owned()), true)
        else {
            panic!("the other track is fetched");
        };
        assert_eq!(english.id, "a.en");
        // The first one arrives, or fails, without being shown.
        assert_eq!(
            captions.text_found(".es", Err(String::new())),
            CaptionStep::Wait
        );
        assert!(captions.loading());
        assert!(matches!(
            captions.text_found("a.en", text("hello")),
            CaptionStep::Show { track, .. } if track.id == "a.en"
        ));
    }

    #[test]
    fn only_what_the_user_asked_for_is_answered_with_a_message() {
        for asked in [false, true] {
            let mut captions = Captions::default();
            captions.want(Choice::Kept("ja".to_owned()), asked);
            assert_eq!(
                captions.tracks_found(Ok(offered())),
                CaptionStep::Missing { asked }
            );
            assert!(!captions.loading());

            let mut captions = Captions::default();
            captions.want(Choice::Kept("es".to_owned()), asked);
            assert_eq!(
                captions.tracks_found(Err(String::new())),
                CaptionStep::Failed { asked }
            );
            assert!(captions.unavailable() && !captions.loading());
            // Asking again tries again.
            assert_eq!(
                captions.want(Choice::Kept("es".to_owned()), asked),
                CaptionStep::LoadTracks
            );
        }
        // The menu's list says so itself.
        let mut captions = Captions::default();
        assert_eq!(captions.list(), CaptionStep::LoadTracks);
        assert_eq!(captions.list(), CaptionStep::Wait);
        assert_eq!(captions.tracks_found(Err(String::new())), CaptionStep::Wait);
        // A video without captions has no first track to fall back to.
        let mut captions = Captions::default();
        captions.want(Choice::Any(vec!["en".to_owned()]), true);
        assert_eq!(
            captions.tracks_found(Ok(Vec::new())),
            CaptionStep::Missing { asked: true }
        );
    }
}
