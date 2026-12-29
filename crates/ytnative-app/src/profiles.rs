//! Profiles: switching between separate libraries, such as one to study with
//! and one for music, each with its own For you.

use super::*;
use ytnative_storage::library::Profile;

/// What a view asks to do with profiles.
#[derive(Clone, Debug, PartialEq)]
pub enum ProfileAction {
    Switch(u32),
    /// The name typed for a new one.
    SetNewName(String),
    /// Whether the new one uses the account in use too.
    SetKeepAccount(bool),
    /// Makes a profile with the name typed, and uses it.
    Add,
    /// The row being renamed and its text; `None` closes the field.
    SetRenaming(Option<(u32, String)>),
    Rename {
        id: u32,
        name: String,
    },
    /// The row asking whether to remove it.
    SetRemoving(Option<u32>),
    Remove(u32),
}

/// The Accounts page's part about profiles.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ProfileForm {
    pub new_name: String,
    /// The new profile starts signed out, even while an account is in use.
    pub signed_out: bool,
    pub renaming: Option<(u32, String)>,
    pub removing: Option<u32>,
}

/// The name a profile goes by; the first one has none of its own at first.
pub fn profile_name(locale: ytnative_i18n::Locale, profile: &Profile) -> std::borrow::Cow<'_, str> {
    if profile.name.is_empty() {
        ytnative_i18n::gettext(locale, "Main profile")
    } else {
        profile.name.as_str().into()
    }
}

impl State {
    /// Makes the profile the form describes. `None` when its name will not do.
    fn create_profile(&mut self) -> Option<u32> {
        let id = self.library.add_profile(&self.profile_form.new_name)?;
        if self.signed_in() && !self.profile_form.signed_out {
            self.library.share_account(id);
        }
        Some(id)
    }

    /// Brings out the profile `id` with its preferences, and closes what
    /// belonged to the one left. Returns `false` when there is nothing to do.
    fn change_profile(&mut self, id: u32) -> bool {
        let preferences = self.settings.recommendations.clone();
        let Some(preferences) = self.library.switch_profile(id, preferences) else {
            return false;
        };
        self.settings.recommendations = preferences.sanitized();
        self.profile_form = ProfileForm::default();
        self.expired_account = None;
        // What the other profile looked for and was looking at.
        self.query.clear();
        self.search_query.clear();
        self.suggestions.clear();
        self.suggestion_cursor = None;
        self.recent_searches.clear();
        self.results = Default::default();
        self.results_channels = Listing::Idle;
        self.results_playlists = Listing::Idle;
        self.results_more = None;
        self.results_more_state = Fetch::Idle;
        self.page = None;
        self.playlist_details = None;
        self.deleting.clear();
        self.renaming = None;
        self.removing = None;
        self.view = View::Home;
        self.feed_filter = FeedFilter::ForYou;
        true
    }
}

impl App {
    pub(super) fn apply_profile(&mut self, ctx: &egui::Context, action: ProfileAction) {
        match action {
            ProfileAction::Switch(id) => self.switch_profile(ctx, id),
            ProfileAction::SetNewName(name) => self.state.profile_form.new_name = name,
            ProfileAction::SetKeepAccount(keep) => self.state.profile_form.signed_out = !keep,
            ProfileAction::Add => {
                if let Some(id) = self.state.create_profile() {
                    self.switch_profile(ctx, id);
                }
            }
            ProfileAction::SetRenaming(renaming) => {
                if self.state.profile_form.renaming.is_none() && renaming.is_some() {
                    ctx.memory_mut(|memory| {
                        memory.request_focus(egui::Id::unique("rename profile"));
                    });
                }
                self.state.profile_form.renaming = renaming;
            }
            ProfileAction::Rename { id, name } => {
                if self.state.library.rename_profile(id, &name) {
                    self.save_library();
                }
                self.state.profile_form.renaming = None;
            }
            ProfileAction::SetRemoving(id) => self.state.profile_form.removing = id,
            ProfileAction::Remove(id) => {
                if self.state.library.remove_profile(id) {
                    self.save_library();
                }
                self.state.profile_form = ProfileForm::default();
            }
        }
    }

    /// Everything on the screen belongs to the profile left: its videos close
    /// with their places kept, and Home opens on the other one's For you.
    fn switch_profile(&mut self, ctx: &egui::Context, id: u32) {
        let known = self
            .state
            .library
            .profiles()
            .iter()
            .any(|profile| profile.id == id);
        if !known || self.state.library.profile().id == id {
            return;
        }
        self.remember_position();
        self.sync_open_tabs();
        self.stop_playback(ctx);
        self.state.video_tabs = Default::default();
        if self.state.sign_in_window != SignInWindow::Closed {
            self.cancel_sign_in_window();
        }
        if !self.state.change_profile(id) {
            return;
        }
        lifecycle::restore_open_tabs(&mut self.state);
        self.suggested.clear();
        self.query_changed = None;
        self.next_shorts = watch::NextShorts::default();
        self.save_settings();
        self.save_library();
        let account = self
            .state
            .library
            .active_account
            .and_then(|id| self.state.library.account(id).cloned());
        // Both answers load Home again, with a session of its own.
        self.begin_account_change();
        match account {
            Some(account) => {
                self.state.switching_account = Some(account.id);
                self.backend.send(Command::Switch(account));
            }
            None => self.backend.send(Command::SignOut),
        }
        let locale = self.state.settings.language;
        let name = profile_name(locale, self.state.library.profile()).into_owned();
        self.state.notice = Some(ytnative_i18n::format(
            locale,
            "Profile: {name}",
            &[("name", &name)],
        ));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_profile_brings_its_own_preferences_and_opens_on_for_you() {
        let mut state = State {
            query: "derivatives".to_owned(),
            search_query: "derivatives".to_owned(),
            recent_searches: vec!["derivatives".to_owned()],
            page: Some(Page::Playlist {
                id: "local-study".to_owned(),
                name: "Study".to_owned(),
            }),
            view: View::Playlist,
            feed_filter: FeedFilter::Today,
            ..State::default()
        };
        state.settings.recommendations.interests = "physics".to_owned();
        state
            .library
            .record_watch(Video::from_id("lecture0001".to_owned()), 1);
        assert!(!state.change_profile(9), "there is no such profile");
        assert_eq!(state.view, View::Playlist);

        let music = state.library.add_profile("Music").unwrap();
        state.profile_form.removing = Some(music);
        assert!(state.change_profile(music));
        assert_eq!(state.settings.recommendations.interests, "");
        assert!(state.library.history().is_empty());
        assert!(state.query.is_empty() && state.recent_searches.is_empty());
        assert!(state.page.is_none());
        assert_eq!(
            (state.view, state.feed_filter),
            (View::Home, FeedFilter::ForYou)
        );
        assert_eq!(state.profile_form, ProfileForm::default());

        state.settings.recommendations.interests = "jazz".to_owned();
        assert!(state.change_profile(1));
        assert_eq!(state.settings.recommendations.interests, "physics");
        assert!(state.library.watched("lecture0001"));
        assert!(state.change_profile(music));
        assert_eq!(state.settings.recommendations.interests, "jazz");
    }

    #[test]
    fn a_new_profile_can_keep_the_account_and_starts_on_its_own_for_you() {
        let mut state = State {
            account: AccountState::SignedIn(7),
            ..State::default()
        };
        state.library.active_account = Some(7);
        for (name, signed_out) in [("Shared", false), ("Alone", true)] {
            state.profile_form.new_name = name.to_owned();
            state.profile_form.signed_out = signed_out;
            let id = state.create_profile().unwrap();
            assert_eq!(state.create_profile(), None, "the name is taken now");
            assert!(state.change_profile(id));
            assert_eq!(
                state.library.active_account.is_none(),
                signed_out,
                "{name} asked for it"
            );
            assert_eq!(
                state.settings.recommendations.prefer_local, !signed_out,
                "{name} starts on its own only when it shares the account"
            );
            assert!(state.change_profile(1));
            assert_eq!(state.library.active_account, Some(7));
            assert!(!state.settings.recommendations.prefer_local);
        }

        // Without an account in use there is none to keep.
        state.account = AccountState::Failed("expired".to_owned());
        state.profile_form.new_name = "Later".to_owned();
        let id = state.create_profile().unwrap();
        assert!(state.change_profile(id));
        assert_eq!(state.library.active_account, None);
    }

    #[test]
    fn each_profile_remembers_where_its_for_you_comes_from() {
        let mut state = State {
            account: AccountState::SignedIn(7),
            ..State::default()
        };
        state.settings.recommendations.prefer_local = true;
        let music = state.library.add_profile("Music").unwrap();
        assert!(state.change_profile(music));
        assert!(state.for_you_from_account());
        assert!(state.change_profile(1));
        assert!(!state.for_you_from_account());
    }

    #[test]
    fn the_first_profile_has_a_translated_name_until_it_gets_one() {
        let locale = ytnative_i18n::Locale::English;
        let mut state = State::default();
        assert_eq!(
            profile_name(locale, state.library.profile()),
            "Main profile"
        );
        state.library.rename_profile(1, "Study");
        assert_eq!(profile_name(locale, state.library.profile()), "Study");
    }
}
