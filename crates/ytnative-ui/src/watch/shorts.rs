//! The Shorts layout of the watch page.

use super::menus::{save_menu, share_menu};
use super::{
    Action, Align, Channel, Color32, Frame, Icon, Layout, Locale, Mode, Rating, Rect, RichText,
    Sense, State, Status, Ui, Video, VideoSurface, about_video, player, pos2, theme, tr, trf, vec2,
    widgets,
};

/// Where the Shorts on the stage are while one pushes another off it.
pub(super) struct Slide {
    stage: Rect,
    pub(super) new: Rect,
    leaving: Option<Rect>,
}

impl Slide {
    pub(super) fn on(ui: &Ui, state: &mut State, stage: Rect) -> Self {
        let mut at = Self {
            stage,
            new: stage,
            leaving: None,
        };
        if let Some(slide) = &mut state.short_slide {
            let (new, leaving) = slide.offsets(ui.input(|input| input.time));
            let moved = |offset: f32| stage.translate(vec2(0.0, offset * stage.height()));
            at.new = moved(new);
            at.leaving = Some(moved(leaving));
            ui.ctx().request_repaint();
        }
        at
    }

    /// Draws without leaving the stage, while something moves on it.
    pub(super) fn clipped(&self, ui: &mut Ui, draw: impl FnOnce(&mut Ui)) {
        let clip = ui.clip_rect();
        if self.leaving.is_some() {
            ui.set_clip_rect(clip.intersect(self.stage));
        }
        draw(ui);
        ui.set_clip_rect(clip);
    }

    /// The Short on its way out. Drawn after everything else on the page, so
    /// that nothing else changes its id when it goes.
    pub(super) fn draw_leaving(
        &self,
        ui: &mut Ui,
        state: &State,
        surface: Option<&VideoSurface>,
        captioned: bool,
    ) {
        let (Some(rect), Some(slide)) = (self.leaving, &state.short_slide) else {
            return;
        };
        self.clipped(ui, |ui| {
            player::leaving_short(ui, rect, state, &slide.leaving, surface);
            if captioned {
                // What is leaving takes no clicks.
                caption(ui, state, &slide.leaving, rect, &mut Vec::new());
            }
        });
    }
}

/// The title and the channel, over the top of a Short's picture.
fn caption(ui: &mut Ui, state: &State, short: &Video, picture: Rect, actions: &mut Vec<Action>) {
    let locale: Locale = state.settings.language;
    let rect = Rect::from_min_size(
        picture.min + vec2(12.0, 12.0),
        vec2((picture.width() - 24.0).max(1.0), 64.0),
    );
    let mut ui = ui.new_child(egui::UiBuilder::new().max_rect(rect));
    Frame::new()
        .fill(Color32::from_black_alpha(120))
        .corner_radius(8)
        .inner_margin(8)
        .show(&mut ui, |ui| {
            let replacement = state.dearrow_replacement_title(short);
            let title = replacement.unwrap_or(short.title.as_str());
            let hover_title = if replacement.is_some() && !short.title.is_empty() {
                trf(
                    locale,
                    "Original title: {title}",
                    &[("title", &short.title)],
                )
            } else {
                short.title.clone()
            };
            ui.add(
                egui::Label::new(
                    RichText::new(title.replace(['\r', '\n'], " "))
                        .font(theme::semibold(15.0))
                        .color(Color32::WHITE),
                )
                .truncate(),
            )
            .on_hover_text(hover_title);
            if let Some(channel) = &short.channel {
                let response = ui
                    .add(
                        egui::Label::new(
                            RichText::new(channel.replace(['\r', '\n'], " ")).color(Color32::WHITE),
                        )
                        .truncate()
                        .sense(Sense::click()),
                    )
                    .on_hover_text(channel);
                if response.clicked()
                    && let Some(id) = &short.channel_id
                {
                    actions.push(Action::OpenChannel(Channel {
                        id: id.clone(),
                        name: channel.clone(),
                        avatar: None,
                    }));
                }
            }
        });
}

/// Asks once for the picture of the Short that comes next, so that it is
/// there to slide in. Waits until the one being watched plays.
fn ready_next_picture(ui: &Ui, state: &State, surface: Option<&VideoSurface>) {
    if state.short_slide.is_some() || surface.is_some_and(VideoSurface::waiting_for_frame) {
        return;
    }
    let Some(next) = state.next_video().filter(|video| video.short) else {
        return;
    };
    let key = egui::Id::unique("next-short-picture");
    let wanted = egui::Id::unique(&next.id);
    if ui.ctx().data(|data| data.get_temp::<egui::Id>(key)) != Some(wanted) {
        ui.ctx().data_mut(|data| data.insert_temp(key, wanted));
        let _ = widgets::video_thumbnail(ui, state, next);
    }
}

/// Shorts have their own upright stage and action rail. Details and
/// comments remain available in a separate scrolling panel rather than
/// making the video scroll away when the wheel switches Shorts.
pub(super) fn shorts(
    ui: &mut Ui,
    state: &mut State,
    status: Option<&Status>,
    surface: Option<&VideoSurface>,
    actions: &mut Vec<Action>,
) {
    let locale: Locale = state.settings.language;
    let Some(watching) = state.watching.clone() else {
        return;
    };
    let panel_id = ui.scope_id().with("short-details");
    let mut details_open = ui
        .ctx()
        .data(|data| data.get_temp::<bool>(panel_id))
        .unwrap_or(false);
    let has_panel = details_open && ui.available_width() > 900.0;
    // The widest action includes an icon, its gap and the pill's padding.
    // Reserve room for the scrollbar too, so its labels remain readable.
    let share_width = ui
        .painter()
        .layout_no_wrap(
            tr(locale, "Share").into(),
            theme::medium(14.0),
            state.palette.text,
        )
        .size()
        .x
        + 18.0
        + 6.0
        + 28.0;
    let rail_width = share_width + ui.spacing().scroll.bar_width + 12.0;
    let gap = 16.0;
    let panel_width = if has_panel { 340.0 } else { 0.0 };
    let available = (ui.available_width() - panel_width - rail_width - gap).max(100.0);
    let height = (ui.available_height() - 8.0)
        .clamp(180.0, 900.0)
        .min(available * 16.0 / 9.0);
    let width = height * 9.0 / 16.0;
    let total = width + rail_width + gap + panel_width;
    let left = ui.max_rect().left() + ((ui.available_width() - total) / 2.0).max(0.0);
    let video = Rect::from_min_size(pos2(left, ui.cursor().top()), vec2(width, height));
    let slide = Slide::on(ui, state, video);
    slide.clipped(ui, |ui| {
        player::player(ui, slide.new, state, status, surface, Mode::Short, actions);
        caption(ui, state, &watching, slide.new, actions);
    });
    let rail_rect = Rect::from_min_size(
        pos2(video.right() + gap, video.top()),
        vec2(rail_width, height),
    );
    let mut rail = ui.new_child(
        egui::UiBuilder::new()
            .max_rect(rail_rect)
            .layout(Layout::top_down(Align::Center)),
    );
    rail.set_clip_rect(rail_rect.intersect(ui.clip_rect()));
    let previous = state.previous_video().is_some();
    let next = state.next_video().is_some() || state.playing_more.is_some();
    egui::ScrollArea::vertical()
        .id_salt("short-actions")
        .max_height(height)
        .auto_shrink(false)
        .show(&mut rail, |rail| {
            rail.spacing_mut().item_spacing.y = 12.0;
            rail.add_space(((height - 420.0) / 2.0).max(0.0));
            rail.add_enabled_ui(previous, |ui| {
                if widgets::icon_button(
                    ui,
                    Icon::ChevronUp,
                    24.0,
                    &tr(locale, "Previous Short (↑)"),
                )
                .clicked()
                {
                    actions.push(Action::PlayPrevious);
                }
            });
            rail.add_enabled_ui(next, |ui| {
                if widgets::icon_button(ui, Icon::ChevronDown, 24.0, &tr(locale, "Next Short (↓)"))
                    .clicked()
                {
                    actions.push(Action::PlayNext);
                }
            });
            let rating = state.rating.ready().copied();
            for (icon, wanted, hint) in [
                (Icon::ThumbsUp, Rating::Like, tr(locale, "Liked")),
                (Icon::ThumbsDown, Rating::Dislike, tr(locale, "Disliked")),
            ] {
                let response = rail
                    .add_enabled_ui(
                        state.signed_in()
                            && rating.is_some()
                            && !state.rating_pending.contains(&watching.id),
                        |ui| {
                            if widgets::icon_button(ui, icon, 24.0, &hint).clicked() {
                                actions.push(Action::Rate(if rating == Some(wanted) {
                                    Rating::None
                                } else {
                                    wanted
                                }));
                            }
                        },
                    )
                    .response;
                if !state.signed_in() {
                    response.on_disabled_hover_text(tr(locale, "Sign in to rate"));
                }
            }
            if widgets::button(
                rail,
                &state.palette,
                &tr(locale, "Comments"),
                widgets::ButtonStyle::Normal,
            )
            .clicked()
            {
                details_open = !details_open;
            }
            share_menu(rail, state, &watching, status, actions);
            save_menu(rail, state, &watching, actions);
            if widgets::button(
                rail,
                &state.palette,
                &tr(locale, "Details"),
                widgets::ButtonStyle::Normal,
            )
            .clicked()
            {
                details_open = !details_open;
            }
        });
    // Throttle wheel navigation: one gesture must not consume an entire
    // source list, and scrolling the details panel never changes video.
    if ui.rect_contains_pointer(video) && !state.scrolling.gliding() {
        let delta = ui.input(|input| input.smooth_scroll_delta.y);
        let now = ui.input(|input| input.time);
        let wheel_id = ui.scope_id().with("short-wheel-at");
        let previous = ui
            .ctx()
            .data(|data| data.get_temp::<f64>(wheel_id))
            .unwrap_or(-1.0);
        if delta.abs() > 2.0 && now - previous > 0.65 {
            actions.push(if delta < 0.0 {
                Action::PlayNext
            } else {
                Action::PlayPrevious
            });
            ui.ctx().data_mut(|data| data.insert_temp(wheel_id, now));
        }
    }
    ui.ctx()
        .data_mut(|data| data.insert_temp(panel_id, details_open));
    if details_open {
        if has_panel {
            let rect = Rect::from_min_size(
                pos2(rail_rect.right() + 8.0, video.top()),
                vec2(panel_width - 8.0, height),
            );
            let mut panel = ui.new_child(egui::UiBuilder::new().max_rect(rect));
            egui::ScrollArea::vertical()
                .id_salt("short-comments")
                .show(&mut panel, |ui| {
                    if ui.button(tr(locale, "Close details")).clicked() {
                        ui.ctx().data_mut(|data| data.insert_temp(panel_id, false));
                    }
                    about_video(ui, state, &watching, status, true, actions);
                });
        } else {
            egui::Window::new(tr(locale, "Description and comments"))
                .id(ui.scope_id().with("short-details-window"))
                .open(&mut details_open)
                .default_width(360.0)
                .resizable(true)
                .show(ui.ctx(), |ui| {
                    egui::ScrollArea::vertical().show(ui, |ui| {
                        about_video(ui, state, &watching, status, true, actions);
                    });
                });
            ui.ctx()
                .data_mut(|data| data.insert_temp(panel_id, details_open));
        }
    }
    slide.draw_leaving(ui, state, surface, true);
    ready_next_picture(ui, state, surface);
}
