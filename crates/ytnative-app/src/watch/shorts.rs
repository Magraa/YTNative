//! Keeps Shorts coming: when the list one was opened from runs out, YouTube
//! says which Shorts follow, as it does on youtube.com. Going from one to
//! another slides them, up for the next and down for the one before.

use super::{App, Command, Duration, Instant, State, Video, View};
use std::collections::HashSet;

/// Asks for more once fewer Shorts than this follow the one being watched.
const FEW: usize = 3;
/// How long to wait after an answer that brought nothing new.
const RETRY_AFTER: Duration = Duration::from_secs(60);
/// How long one Short takes to push another off the stage, in seconds.
const SLIDE_FOR: f64 = 0.3;

/// One Short pushing another off the stage.
#[derive(Debug)]
pub struct ShortSlide {
    /// The Short on its way out.
    pub leaving: Video,
    /// Back to the Short before: both move down.
    back: bool,
    /// When a frame first drew it, by the interface's clock.
    started: Option<f64>,
}

impl ShortSlide {
    pub fn new(leaving: Video, back: bool) -> Self {
        Self {
            leaving,
            back,
            started: None,
        }
    }

    /// How far below the stage the new Short and the one leaving are, in
    /// heights of the stage; above it when negative. The clock starts at the
    /// first frame drawn: opening a video can hold up the frame before it.
    pub fn offsets(&mut self, now: f64) -> (f32, f32) {
        let started = *self.started.get_or_insert(now);
        let passed = ((now - started) / SLIDE_FOR).clamp(0.0, 1.0) as f32;
        let left = 1.0 - egui::emath::easing::cubic_out(passed);
        if self.back {
            (-left, 1.0 - left)
        } else {
            (left, left - 1.0)
        }
    }

    fn over(&self, now: f64) -> bool {
        self.started.is_some_and(|at| now - at >= SLIDE_FOR)
    }
}

#[derive(Default)]
pub(crate) struct NextShorts {
    /// The Short whose followers were asked for and have not arrived.
    asked: Option<String>,
    fruitless: Option<Instant>,
}

impl State {
    /// How opening `video` moves the Short on the stage, if it is a switch
    /// from one Short to another there.
    pub(super) fn slide_to(&self, video: &Video) -> Option<ShortSlide> {
        let leaving = self.watching.as_ref().filter(|leaving| {
            leaving.short
                && video.short
                && leaving.id != video.id
                && self.view == View::Watch
                && !self.pip_open
        })?;
        let back = self
            .previous_video()
            .is_some_and(|previous| previous.id == video.id);
        Some(ShortSlide::new(leaving.clone(), back))
    }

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
    /// Forgets the Short that slid away once it is off the stage, or the
    /// stage is off the screen.
    pub(crate) fn end_short_slide(&mut self, now: f64) {
        let on_stage = self.state.view == View::Watch && self.state.watching_short();
        if on_stage
            && self
                .state
                .short_slide
                .as_ref()
                .is_some_and(|slide| !slide.over(now))
        {
            return;
        }
        self.state.short_slide = None;
        if let Some(surface) = &self.surface {
            surface.drop_kept();
        }
    }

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
    fn the_next_short_comes_from_below_and_the_one_before_from_above() {
        let mut state = watching("b", &["a", "b", "c"]);
        state.view = View::Watch;
        for (to, from) in [("c", 1.0), ("a", -1.0)] {
            let mut slide = state.slide_to(&short(to)).expect("one Short to another");
            assert_eq!(slide.leaving.id, "b");
            // Nothing has moved until a frame draws it, however late.
            assert!(!slide.over(100.0));
            assert_eq!(slide.offsets(5.0), (from, 0.0));
            let mut last = from;
            for step in 1..=10 {
                let now = 5.0 + SLIDE_FOR * f64::from(step) / 10.0;
                let (new, leaving) = slide.offsets(now);
                assert!(new.abs() < last.abs(), "it never stops or turns back");
                assert!(
                    ((new - leaving).abs() - 1.0).abs() < 1e-5,
                    "the two stay edge to edge"
                );
                last = new;
            }
            assert_eq!(slide.offsets(5.0 + SLIDE_FOR), (0.0, -from));
            assert!(slide.over(5.0 + SLIDE_FOR + 0.001));
        }
    }

    #[test]
    fn only_a_switch_between_shorts_on_the_stage_slides() {
        let mut state = watching("a", &["a", "b"]);
        state.view = View::Watch;
        assert!(state.slide_to(&short("b")).is_some());
        assert!(state.slide_to(&short("a")).is_none(), "the same Short");
        assert!(state.slide_to(&Video::from_id("b".into())).is_none());
        state.pip_open = true;
        assert!(state.slide_to(&short("b")).is_none(), "it plays elsewhere");
        state.pip_open = false;
        state.view = View::Results;
        assert!(state.slide_to(&short("b")).is_none(), "opened from a list");
        state.view = View::Watch;
        state.watching.as_mut().unwrap().short = false;
        assert!(state.slide_to(&short("b")).is_none(), "from a video");
        state.watching = None;
        assert!(state.slide_to(&short("b")).is_none());
    }

    #[test]
    fn hidden_shorts_do_not_come_up() {
        let mut state = watching("a", &[]);
        state.library.hide_video("b".into());
        assert!(state.add_next_shorts("a", vec![short("b"), short("c")]));
        assert_eq!(ids(&state), ["a", "c"]);
    }
}
