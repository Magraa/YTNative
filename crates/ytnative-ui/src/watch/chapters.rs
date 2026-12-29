//! The chapters: beside the video, or under its description where Up next
//! does not sit beside it. The current one is marked; a click seeks.

use egui::text::LayoutJob;

use super::{
    Action, Align, Locale, Response, Sense, State, Status, Ui, pos2, theme, tr, util, vec2, widgets,
};
use ytnative_appearance::theme::Palette;
use ytnative_core::model::{Chapter, Details};

/// The part of the video's height the list beside it takes at most, so that
/// Up next starts beside the video too.
const HEIGHT_BESIDE: f32 = 0.6;
/// About five rows: beside a small video the list stays worth scrolling.
const MIN_HEIGHT_BESIDE: f32 = 160.0;
const ROW_PADDING: f32 = 10.0;

fn details(state: &State) -> Option<&Details> {
    state
        .details
        .ready()
        .filter(|details| !details.chapters.is_empty())
}

/// The chapter the playhead is in: the last one that has started.
fn current(chapters: &[Chapter], status: Option<&Status>) -> Option<usize> {
    let position = status.map_or(0.0, |status| status.position);
    chapters
        .iter()
        .rposition(|chapter| f64::from(chapter.seconds) <= position)
}

/// All the chapters, as a section of the page.
pub(super) fn chapters_below(
    ui: &mut Ui,
    state: &State,
    status: Option<&Status>,
    actions: &mut Vec<Action>,
) {
    let Some(details) = details(state) else {
        return;
    };
    let current = current(&details.chapters, status);
    ui.add_space(24.0);
    section(ui, state, details, |ui| {
        rows(ui, state, details, current, None, actions);
    });
}

/// The chapters at the top of the column beside the video, in a list of
/// their own that follows the video: Up next stays in reach under a long one.
pub(super) fn chapters_beside(
    ui: &mut Ui,
    state: &State,
    status: Option<&Status>,
    video_height: f32,
    actions: &mut Vec<Action>,
) {
    let Some(details) = details(state) else {
        return;
    };
    let current = current(&details.chapters, status);
    section(ui, state, details, |ui| {
        // Reveal the current chapter when it changes, not on every frame: the
        // list can then be scrolled, and never moves under the pointer.
        let key = egui::Id::unique(("chapter-in-view", details.id.as_str()));
        egui::ScrollArea::vertical()
            .id_salt(("watch-chapters", details.id.as_str()))
            .max_height((video_height * HEIGHT_BESIDE).max(MIN_HEIGHT_BESIDE))
            .auto_shrink([false, true])
            .show(ui, |ui| {
                let shown = ui.ctx().data(|data| data.get_temp::<usize>(key));
                let reveal = current
                    .filter(|_| shown != current && !ui.rect_contains_pointer(ui.clip_rect()));
                if let Some(index) = reveal {
                    ui.ctx().data_mut(|data| data.insert_temp(key, index));
                }
                rows(ui, state, details, current, reveal, actions);
            });
    });
    ui.add_space(24.0);
}

fn section(ui: &mut Ui, state: &State, details: &Details, rows: impl FnOnce(&mut Ui)) {
    let locale: Locale = state.settings.language;
    widgets::section(
        ui,
        &state.palette,
        &tr(locale, "Chapters"),
        Some(details.chapters.len()),
        rows,
    );
}

fn rows(
    ui: &mut Ui,
    state: &State,
    details: &Details,
    current: Option<usize>,
    reveal: Option<usize>,
    actions: &mut Vec<Action>,
) {
    for (index, chapter) in details.chapters.iter().enumerate() {
        let response = row(ui, &state.palette, chapter, Some(index) == current);
        if Some(index) == reveal {
            response.scroll_to_me(Some(Align::Center));
        }
        if response.clicked() {
            actions.push(Action::SeekTo {
                seconds: f64::from(chapter.seconds),
                exact: true,
            });
        }
    }
}

/// `00:00  Intro` on one line; a name that does not fit is cut, and shown
/// whole on hover.
fn row(ui: &mut Ui, palette: &Palette, chapter: &Chapter, current: bool) -> Response {
    let height = widgets::line(ui) + 12.0;
    let (rect, response) =
        ui.allocate_exact_size(vec2(ui.available_width(), height), Sense::click());
    if !ui.is_rect_visible(rect) {
        return response;
    }
    let format = |color| egui::TextFormat::simple(theme::regular(14.0), color);
    let mut job = LayoutJob::default();
    job.append(
        &util::duration(f64::from(chapter.seconds)),
        0.0,
        format(palette.secondary),
    );
    job.append(&chapter.name, 10.0, format(palette.text));
    job.wrap.max_width = (rect.width() - 2.0 * ROW_PADDING).max(1.0);
    job.wrap.max_rows = 1;
    job.wrap.break_anywhere = true;
    let galley = ui.painter().layout_job(job);
    let cut = galley.elided;
    widgets::row_fill(ui, palette, rect, &response, current);
    let at = pos2(
        rect.left() + ROW_PADDING,
        rect.center().y - galley.size().y / 2.0,
    );
    ui.painter()
        .with_clip_rect(rect.intersect(ui.clip_rect()))
        .galley(at, galley, palette.text);
    if cut {
        response.on_hover_text(&chapter.name)
    } else {
        response
    }
}
