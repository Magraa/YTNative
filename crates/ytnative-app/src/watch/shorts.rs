//! Keeps Shorts coming: when the list one was opened from runs out, YouTube
//! says which Shorts follow, as it does on youtube.com.

use super::{App, Command, Duration, Instant, State, Video};
use std::collections::HashSet;

/// Asks for more once fewer Shorts than this follow the one being watched.
const FEW: usize = 3;
/// How long to wait after an answer that brought nothing new.
const RETRY_AFTER: Duration = Duration::from_secs(60);

#[derive(Default)]
pub(crate) struct NextShorts {
    /// The Short whose followers were asked for and have not arrived.
    asked: Option<String>,
    fruitless: Option<Instant>,
}

impl State {
    /// The Short to continue from, once few are left. A queue or a playlist
    /// decides for itself what comes next. Runs every frame.
    fn shorts_run_out_at(&self) -> Option<&str> {
        let watching = self.watching.as_ref()?;
        if !self.loops_short(watching) || !self.queue.is_empty() {
            return None;
        }
        let shorts = || self.following().iter().filter(|video| video.short);
        (shorts().take(FEW).count() < FEW)
            .then(|| shorts().next_back().unwrap_or(watching).id.as_str())
    }

    /// Adds the Shorts that follow `after`, unless the list has moved on.
    /// Returns whether there were any new ones.
    fn add_next_shorts(&mut self, after: &str, shorts: Vec<Video>) -> bool {
        if self.shorts_run_out_at() != Some(after) {
            return true;
        }
        let mut known: HashSet<String> =
            self.up_next.iter().map(|video| video.id.clone()).collect();
        // Opened by a link or from another list: the way back starts here.
        if let Some(watching) = &self.watching
            && known.insert(watching.id.clone())
        {
            self.up_next.insert(0, watching.clone());
        }
        let before = self.up_next.len();
        self.up_next.extend(
            shorts
                .into_iter()
                .filter(|video| !self.library.is_hidden(video) && known.insert(video.id.clone())),
        );
        self.up_next.len() > before
    }
}

impl App {
    pub(crate) fn next_shorts_tick(&mut self) {
        if self.next_shorts.asked.is_some()
            || self
                .next_shorts
                .fruitless
                .is_some_and(|at| at.elapsed() < RETRY_AFTER)
        {
            return;
        }
        let Some(after) = self.state.shorts_run_out_at().map(str::to_owned) else {
            return;
        };
        self.next_shorts.asked = Some(after.clone());
        self.backend.send(Command::LoadNextShorts(after));
    }

    pub(crate) fn on_next_shorts(&mut self, after: &str, shorts: Vec<Video>) {
        self.next_shorts.asked = None;
        let added = self.state.add_next_shorts(after, shorts);
        self.next_shorts.fruitless = (!added).then(Instant::now);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn short(id: &str) -> Video {
        Video {
            short: true,
            ..Video::from_id(id.to_owned())
        }
    }

    fn watching(id: &str, up_next: &[&str]) -> State {
        State {
            watching: Some(short(id)),
            up_next: up_next.iter().map(|id| short(id)).collect(),
            ..State::default()
        }
    }

    fn ids(state: &State) -> Vec<&str> {
        state.up_next.iter().map(|v| v.id.as_str()).collect()
    }

    #[test]
    fn more_shorts_are_wanted_once_few_are_left() {
        assert_eq!(
            watching("a", &["a", "b", "c", "d"]).shorts_run_out_at(),
            None
        );
        assert_eq!(
            watching("b", &["a", "b", "c", "d"]).shorts_run_out_at(),
            Some("d")
        );
        assert_eq!(watching("a", &[]).shorts_run_out_at(), Some("a"));

        let mut state = watching("a", &[]);
        state.queue = vec![short("q")];
        assert_eq!(state.shorts_run_out_at(), None, "the queue comes first");
        state.queue.clear();
        state.playing_playlist = Some("PL".into());
        assert_eq!(state.shorts_run_out_at(), None, "a playlist ends");
        state.playing_playlist = None;
        state.watching.as_mut().unwrap().short = false;
        assert_eq!(state.shorts_run_out_at(), None, "an ordinary video");
    }

    #[test]
    fn next_shorts_follow_the_list_once_each() {
        let mut state = watching("b", &["a", "b", "c"]);
        assert!(state.add_next_shorts("c", vec![short("b"), short("d"), short("d"), short("e")]));
        assert_eq!(ids(&state), ["a", "b", "c", "d", "e"]);
        assert_eq!(state.next_video().map(|v| v.id.as_str()), Some("c"));

        // The list has moved on: a late answer changes nothing, and is no
        // reason to stop asking.
        assert!(state.add_next_shorts("c", vec![short("x")]));
        assert_eq!(ids(&state).len(), 5);
        // Nothing new: worth waiting before asking again.
        let mut state = watching("c", &["a", "b", "c"]);
        assert!(!state.add_next_shorts("c", vec![short("a")]));
    }

    #[test]
    fn a_short_opened_by_link_can_be_returned_to() {
        let mut state = watching("a", &[]);
        assert!(state.add_next_shorts("a", vec![short("b"), short("c")]));
        assert_eq!(ids(&state), ["a", "b", "c"]);
        state.watching = Some(short("b"));
        assert_eq!(state.previous_video().map(|v| v.id.as_str()), Some("a"));
    }

    #[test]
    fn hidden_shorts_do_not_come_up() {
        let mut state = watching("a", &[]);
        state.library.hide_video("b".into());
        assert!(state.add_next_shorts("a", vec![short("b"), short("c")]));
        assert_eq!(ids(&state), ["a", "c"]);
    }
}
