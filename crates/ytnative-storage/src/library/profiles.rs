//! Profiles: one person's separate libraries, such as one to study with and
//! one for music. None is an account; each has its own subscriptions,
//! history, playlists and recommendations, and remembers the YouTube account
//! it uses, if any.
//!
//! The [`Library`]'s own lists are those of the profile in use, so nothing
//! else has to know about profiles. The others wait in `profiles`.

use std::sync::Arc;

use serde::{Deserialize, Serialize};

use super::{DevicePlaylist, Library, Watched};
use crate::settings::Recommendations;
use ytnative_core::model::{Channel, Video};

/// Maximum number of profiles, the one in use included.
pub const PROFILES_LIMIT: usize = 10;
/// The longest a profile's name is kept, in characters.
pub const PROFILE_NAME_LIMIT: usize = 40;
/// The profile a library starts with.
const FIRST_PROFILE: u32 = 1;

/// Which profile a list belongs to.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Profile {
    pub id: u32,
    /// Blank for the first profile until it is given a name.
    #[serde(default)]
    pub name: String,
}

impl Default for Profile {
    fn default() -> Self {
        Self {
            id: FIRST_PROFILE,
            name: String::new(),
        }
    }
}

impl Profile {
    pub(super) fn is_first(&self) -> bool {
        *self == Self::default()
    }
}

/// What a profile keeps while another one is in use.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub(super) struct Shelf {
    #[serde(flatten)]
    profile: Profile,
    subscriptions: Arc<Vec<Channel>>,
    history: Arc<Vec<Watched>>,
    watch_later: Arc<Vec<Video>>,
    playlists: Arc<Vec<Arc<DevicePlaylist>>>,
    hidden_videos: Arc<Vec<String>>,
    blocked_channels: Arc<Vec<Channel>>,
    open_tabs: Arc<Vec<Video>>,
    alerts_seen_at: Option<i64>,
    alerts_notified_at: Option<i64>,
    active_account: Option<u32>,
    always_audio_only: bool,
    /// The settings file has those of the profile in use.
    recommendations: Recommendations,
}

/// `name` as a profile keeps it, or `None` when nothing is left of it.
fn tidy(name: &str) -> Option<String> {
    let name: String = name.trim().chars().take(PROFILE_NAME_LIMIT).collect();
    let name = name.trim_end();
    (!name.is_empty()).then(|| name.to_owned())
}

impl Library {
    /// The profile in use.
    pub fn profile(&self) -> &Profile {
        &self.profile
    }

    /// Every profile, in the order they were made.
    pub fn profiles(&self) -> Vec<&Profile> {
        let mut profiles: Vec<&Profile> = self
            .profiles
            .iter()
            .map(|shelf| &shelf.profile)
            .chain([&self.profile])
            .collect();
        profiles.sort_by_key(|profile| profile.id);
        profiles
    }

    /// Whether there is more than the profile in use.
    pub fn has_profiles(&self) -> bool {
        !self.profiles.is_empty()
    }

    pub fn can_add_profile(&self) -> bool {
        self.profiles.len() + 1 < PROFILES_LIMIT
    }

    /// Whether `name` belongs to a profile other than `except`.
    pub fn profile_name_taken(&self, name: &str, except: Option<u32>) -> bool {
        tidy(name).is_some_and(|name| {
            self.profiles()
                .iter()
                .any(|profile| Some(profile.id) != except && profile.name == name)
        })
    }

    /// Makes an empty profile, signed out, and returns its id. `None` when
    /// the name is blank or taken, or there are too many.
    pub fn add_profile(&mut self, name: &str) -> Option<u32> {
        if !self.can_add_profile() || self.profile_name_taken(name, None) {
            return None;
        }
        let profile = Profile {
            id: self.next_profile_id()?,
            name: tidy(name)?,
        };
        let id = profile.id;
        Arc::make_mut(&mut self.profiles).push(Shelf {
            profile,
            ..Shelf::default()
        });
        Some(id)
    }

    /// Lets the waiting profile `id` use the account in use too. Its For you
    /// starts on what is watched in it, or it would show the same videos as
    /// this one.
    pub fn share_account(&mut self, id: u32) {
        let account = self.active_account;
        if let Some(shelf) = Arc::make_mut(&mut self.profiles)
            .iter_mut()
            .find(|shelf| shelf.profile.id == id)
        {
            shelf.active_account = account;
            shelf.recommendations.prefer_local = true;
        }
    }

    fn next_profile_id(&self) -> Option<u32> {
        self.profiles()
            .iter()
            .map(|profile| profile.id)
            .max()
            .unwrap_or(0)
            .checked_add(1)
    }

    /// Whether the name was changed: not to a blank or taken one.
    pub fn rename_profile(&mut self, id: u32, name: &str) -> bool {
        let Some(name) = tidy(name).filter(|name| !self.profile_name_taken(name, Some(id))) else {
            return false;
        };
        let profile = if self.profile.id == id {
            Some(&mut self.profile)
        } else {
            Arc::make_mut(&mut self.profiles)
                .iter_mut()
                .map(|shelf| &mut shelf.profile)
                .find(|profile| profile.id == id)
        };
        let Some(profile) = profile else {
            return false;
        };
        if profile.name == name {
            return false;
        }
        profile.name = name;
        true
    }

    /// Deletes a profile and all it holds. The one in use stays.
    pub fn remove_profile(&mut self, id: u32) -> bool {
        let before = self.profiles.len();
        Arc::make_mut(&mut self.profiles).retain(|shelf| shelf.profile.id != id);
        self.profiles.len() != before
    }

    /// Puts the lists in use away, with their `recommendations`, and brings
    /// out those of the profile `id`. Returns the recommendations it had.
    pub fn switch_profile(
        &mut self,
        id: u32,
        recommendations: Recommendations,
    ) -> Option<Recommendations> {
        let at = self
            .profiles
            .iter()
            .position(|shelf| shelf.profile.id == id)?;
        let next = std::mem::take(&mut Arc::make_mut(&mut self.profiles)[at]);
        let recommended = next.recommendations;
        let left = Shelf {
            profile: std::mem::replace(&mut self.profile, next.profile),
            subscriptions: std::mem::replace(&mut self.subscriptions, next.subscriptions),
            history: std::mem::replace(&mut self.history, next.history),
            watch_later: std::mem::replace(&mut self.watch_later, next.watch_later),
            playlists: std::mem::replace(&mut self.playlists, next.playlists),
            hidden_videos: std::mem::replace(&mut self.hidden_videos, next.hidden_videos),
            blocked_channels: std::mem::replace(&mut self.blocked_channels, next.blocked_channels),
            open_tabs: std::mem::replace(&mut self.open_tabs, next.open_tabs),
            alerts_seen_at: std::mem::replace(&mut self.alerts_seen_at, next.alerts_seen_at),
            alerts_notified_at: std::mem::replace(
                &mut self.alerts_notified_at,
                next.alerts_notified_at,
            ),
            active_account: std::mem::replace(&mut self.active_account, next.active_account),
            always_audio_only: std::mem::replace(
                &mut self.always_audio_only,
                next.always_audio_only,
            ),
            recommendations,
        };
        Arc::make_mut(&mut self.profiles)[at] = left;
        // As when the library is read: the file could have been edited.
        self.open_tabs = Arc::new(super::normalize_open_tabs(self.open_tabs.to_vec()));
        self.reindex();
        Some(recommended)
    }

    /// Takes an account off the list, and from the profiles that used it.
    /// The caller has signed the profile in use out.
    pub fn forget_account(&mut self, id: u32) {
        self.accounts.retain(|account| account.id != id);
        if self
            .profiles
            .iter()
            .any(|shelf| shelf.active_account == Some(id))
        {
            for shelf in Arc::make_mut(&mut self.profiles) {
                shelf.active_account = shelf.active_account.filter(|active| *active != id);
            }
        }
    }

    /// Gives every profile an id of its own; the one in use keeps its id.
    pub(super) fn sanitize_profiles(&mut self) {
        let mut seen = std::collections::HashSet::from([self.profile.id]);
        let mut next = self.next_profile_id().unwrap_or(FIRST_PROFILE);
        let repeated = self
            .profiles
            .iter()
            .any(|shelf| !seen.insert(shelf.profile.id));
        if !repeated {
            return;
        }
        let mut seen = std::collections::HashSet::from([self.profile.id]);
        for shelf in Arc::make_mut(&mut self.profiles) {
            if !seen.insert(shelf.profile.id) {
                shelf.profile.id = next;
                seen.insert(next);
                next = next.saturating_add(1);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::library::Account;
    use ytnative_core::model::AccountSource;

    fn video(id: &str) -> Video {
        Video::from_id(id.to_owned())
    }

    fn channel(id: &str) -> Channel {
        Channel {
            id: id.to_owned(),
            ..Channel::default()
        }
    }

    fn interests(text: &str) -> Recommendations {
        Recommendations {
            interests: text.to_owned(),
            ..Recommendations::default()
        }
    }

    /// Everything a profile keeps, filled in with `tag`.
    fn fill(library: &mut Library, tag: &str) {
        library.push_subscription(channel(&format!("UC{tag}")));
        library.record_watch(video(&format!("{tag}-watched")), 1);
        library.toggle_watch_later(video(&format!("{tag}-later")));
        library.create_playlist(tag);
        library.hide_video(format!("{tag}-hidden"));
        library.block_channel(channel(&format!("UCblocked{tag}")));
        library.set_open_tabs(vec![video(&format!("{tag}-tab"))]);
        library.alerts_seen_at = Some(tag.len() as i64);
        library.alerts_notified_at = Some(tag.len() as i64 + 1);
    }

    fn holds(library: &Library, tag: &str) -> bool {
        library.is_subscribed(&format!("UC{tag}"))
            && library.subscriptions().len() == 1
            && library.watched(&format!("{tag}-watched"))
            && library.history().len() == 1
            && library.in_watch_later(&format!("{tag}-later"))
            && library.playlists().all(|playlist| playlist.name == tag)
            && library.playlists().len() == 1
            && library.is_video_hidden(&format!("{tag}-hidden"))
            && library.is_channel_blocked(&format!("UCblocked{tag}"))
            && library.open_tabs()[0].id == format!("{tag}-tab")
            && library.alerts_seen_at == Some(tag.len() as i64)
            && library.alerts_notified_at == Some(tag.len() as i64 + 1)
    }

    #[test]
    fn each_profile_keeps_its_own_lists_and_the_file_keeps_them_all() {
        let mut library = Library::default();
        fill(&mut library, "study");
        library.active_account = Some(7);
        let stamp = library.history_stamp();
        let music = library.add_profile("  Music ").unwrap();
        assert_eq!(library.history_stamp(), stamp, "adding one changes nothing");
        assert!(holds(&library, "study"));

        let new = library.switch_profile(music, interests("physics")).unwrap();
        assert_eq!(new, Recommendations::default());
        assert_eq!(library.profile().name, "Music");
        assert_eq!(library.active_account, None, "a new profile is signed out");
        assert!(library.history().is_empty() && !library.is_subscribed("UCstudy"));
        assert_ne!(library.history_stamp(), stamp, "the views see the change");
        fill(&mut library, "music");

        let raw = serde_json::to_string(&library).unwrap();
        let mut library: Library = serde_json::from_str(&raw).unwrap();
        assert!(holds(&library, "music"));
        let back = library.switch_profile(1, interests("jazz")).unwrap();
        assert_eq!(back.interests, "physics");
        assert!(holds(&library, "study"));
        assert_eq!(library.active_account, Some(7));
        let again = library.switch_profile(music, back).unwrap();
        assert_eq!(again.interests, "jazz");
        assert!(holds(&library, "music"));
        assert_eq!(
            library.switch_profile(music, Recommendations::default()),
            None
        );
    }

    #[test]
    fn a_library_without_profiles_is_written_as_before() {
        let written = serde_json::to_value(Library::default()).unwrap();
        assert!(written.get("profile").is_none() && written.get("profiles").is_none());
        let mut library: Library = serde_json::from_value(written).unwrap();
        assert_eq!(library.profile(), &Profile::default());
        assert!(!library.has_profiles());
        assert!(library.rename_profile(1, "Study"));
        let again: Library =
            serde_json::from_str(&serde_json::to_string(&library).unwrap()).unwrap();
        assert_eq!(again.profile().name, "Study");
    }

    #[test]
    fn names_are_tidy_and_belong_to_one_profile() {
        let mut library = Library::default();
        assert_eq!(library.add_profile("   "), None);
        let music = library.add_profile("Music").unwrap();
        assert_eq!(library.add_profile(" Music"), None);
        assert!(library.profile_name_taken("Music", None));
        assert!(!library.profile_name_taken("Music", Some(music)));
        assert!(!library.rename_profile(1, "Music") && !library.rename_profile(1, " "));
        assert!(library.rename_profile(1, "Study"));
        assert!(library.rename_profile(music, &"m".repeat(100)));
        let names: Vec<_> = library
            .profiles()
            .iter()
            .map(|profile| profile.name.chars().count())
            .collect();
        assert_eq!(names, [5, PROFILE_NAME_LIMIT]);
        for number in library.profiles().len()..PROFILES_LIMIT {
            assert!(library.add_profile(&format!("p{number}")).is_some());
        }
        assert!(!library.can_add_profile());
        assert_eq!(library.add_profile("one more"), None);
    }

    #[test]
    fn a_removed_profile_is_gone_and_the_one_in_use_stays() {
        let mut library = Library::default();
        let music = library.add_profile("Music").unwrap();
        assert!(!library.remove_profile(library.profile().id));
        assert!(library.remove_profile(music));
        assert!(!library.remove_profile(music));
        assert!(!library.has_profiles());
        assert!(!serde_json::to_string(&library).unwrap().contains("Music"));
    }

    #[test]
    fn a_removed_account_leaves_every_profile() {
        let mut library = Library::default();
        library.accounts.push(Account {
            id: 3,
            name: "Account".into(),
            source: AccountSource::File,
        });
        library.active_account = Some(3);
        let music = library.add_profile("Music").unwrap();
        library.switch_profile(music, Recommendations::default());
        library.forget_account(3);
        assert!(library.accounts.is_empty());
        library.switch_profile(1, Recommendations::default());
        assert_eq!(library.active_account, None);
    }

    #[test]
    fn a_shared_account_starts_the_new_profile_on_its_own_recommendations() {
        let mut library = Library {
            active_account: Some(7),
            ..Library::default()
        };
        let alone = library.add_profile("Alone").unwrap();
        let shared = library.add_profile("Shared").unwrap();
        library.share_account(shared);

        let account_feed = Recommendations::default();
        let new = library
            .switch_profile(shared, account_feed.clone())
            .unwrap();
        assert_eq!(library.active_account, Some(7));
        assert!(new.prefer_local);
        assert!(library.history().is_empty());
        let back = library.switch_profile(1, new).unwrap();
        assert_eq!(back, account_feed, "the first profile keeps its choice");
        assert_eq!(library.active_account, Some(7));
        let new = library.switch_profile(alone, back).unwrap();
        assert_eq!(library.active_account, None);
        assert!(!new.prefer_local);
    }

    #[test]
    fn each_profile_has_its_own_audio_only_choice_and_the_file_keeps_it() {
        let mut library = Library::default();
        let music = library.add_profile("Music").unwrap();
        let written = serde_json::to_value(&library).unwrap();
        assert!(written.get("always_audio_only").is_none(), "off is default");

        library.switch_profile(music, Recommendations::default());
        assert!(!library.always_audio_only);
        library.always_audio_only = true;
        library.switch_profile(1, Recommendations::default());
        assert!(!library.always_audio_only);

        let raw = serde_json::to_string(&library).unwrap();
        let mut library: Library = serde_json::from_str(&raw).unwrap();
        library.switch_profile(music, Recommendations::default());
        assert!(library.always_audio_only);
        let raw = serde_json::to_string(&library).unwrap();
        let library: Library = serde_json::from_str(&raw).unwrap();
        assert!(library.always_audio_only);
    }

    #[test]
    fn a_file_with_repeated_ids_loses_no_profile() {
        let library: Library = serde_json::from_str(
            r#"{"profile":{"id":2,"name":"A"},"profiles":[{"id":2,"name":"B"},{"id":5,"name":"C"},{"id":5,"name":"D"}]}"#,
        )
        .unwrap();
        let profiles: Vec<_> = library
            .profiles()
            .iter()
            .map(|profile| (profile.id, profile.name.clone()))
            .collect();
        let mut ids: Vec<_> = profiles.iter().map(|(id, _)| *id).collect();
        ids.dedup();
        assert_eq!(ids.len(), 4, "{profiles:?}");
        assert_eq!(library.profile().id, 2);
    }
}
