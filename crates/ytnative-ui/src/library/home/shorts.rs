//! Home's Shorts shelf, above the feed.

use egui::Ui;

use ytnative_app::{Action, State};
use ytnative_core::model::{Listing, Video};

/// The Shorts shelf above the feed's grid, when there are shorts.
pub(super) fn shorts_shelf(ui: &mut Ui, state: &State, actions: &mut Vec<Action>) {
    let Listing::Ready(shorts) = &state.shorts else {
        return;
    };
    let shorts: Vec<&Video> = shorts
        .iter()
        .filter(|video| state.shows_feed_video(video))
        .collect();
    if shorts.is_empty() {
        return;
    }
    let id = egui::Id::unique("shorts-shelf-state");
    crate::shorts::shelf(ui, state, id, &shorts, None, actions);
}
