//! Shorts as YouTube lays them out: a shelf of 9:16 cards that scrolls
//! sideways (Home, search results) and a grid of them (the Shorts filter).

use egui::text::LayoutJob;
use egui::{CornerRadius, Rect, RichText, Sense, Stroke, Ui, pos2, vec2};
use ytnative_i18n::{format as trf, gettext as tr};

use crate::{results, widgets};
use ytnative_app::{Action, State};
use ytnative_appearance::icons::Icon;
use ytnative_appearance::theme::{self, RADIUS};
use ytnative_core::model::Video;
use ytnative_core::util;

const CARD_WIDTH: f32 = 156.0;
const CARD_GAP: f32 = 12.0;
const CARD_PAD: f32 = 6.0;

#[derive(Clone, Copy, Default)]
struct ShelfState {
    collapsed: bool,
    offset: f32,
    pending_offset: Option<f32>,
}

/// Whether any of the cards names its channel, so all leave room for one.
fn names_channels<'a>(mut shorts: impl Iterator<Item = &'a Video>) -> bool {
    shorts.any(|video| {
        video
            .channel
            .as_deref()
            .is_some_and(|name| !name.is_empty())
    })
}

fn card_size(channels: bool) -> egui::Vec2 {
    let thumb_h = ((CARD_WIDTH - 2.0 * CARD_PAD) * 16.0 / 9.0).round();
    let text_area = if channels { 88.0 } else { 72.0 };
    vec2(CARD_WIDTH, CARD_PAD + thumb_h + text_area)
}

/// One panel of Shorts scrolling sideways. `shelf_id` keeps its place and
/// whether it is folded; `first` is the place of its first Short in the
/// listing the card cursor and selection count through, when it is in one.
pub(crate) fn shelf(
    ui: &mut Ui,
    state: &State,
    shelf_id: egui::Id,
    shorts: &[&Video],
    first: Option<usize>,
    actions: &mut Vec<Action>,
) {
    let locale = state.settings.language;
    let palette = &state.palette;
    let mut shelf = ui
        .ctx()
        .data(|d| d.get_temp::<ShelfState>(shelf_id))
        .unwrap_or_default();
    let channels = names_channels(shorts.iter().copied());

    egui::Frame::new()
        .fill(palette.panel)
        .corner_radius(CornerRadius::same(RADIUS + 4))
        .stroke(Stroke::new(1.0, palette.outline))
        .inner_margin(egui::Margin::symmetric(14, 12))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            let viewport_w = ui.available_width();
            let content_w =
                shorts.len() as f32 * CARD_WIDTH + shorts.len().saturating_sub(1) as f32 * CARD_GAP;
            let max_offset = (content_w - viewport_w).max(0.0);
            let step = (CARD_WIDTH + CARD_GAP) * 3.0;

            ui.horizontal(|ui| {
                let (pip_rect, _) = ui.allocate_exact_size(vec2(3.5, 16.0), Sense::hover());
                ui.painter()
                    .rect_filled(pip_rect, CornerRadius::same(2), palette.accent);
                ui.label(
                    RichText::new(tr(locale, "Shorts").as_ref())
                        .font(theme::bold(16.0))
                        .color(palette.text),
                );
                ui.label(
                    RichText::new(util::thousands(shorts.len() as u64))
                        .font(theme::regular(13.0))
                        .color(palette.secondary),
                );
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let (toggle_icon, toggle_hint) = if shelf.collapsed {
                        (Icon::ChevronDown, tr(locale, "Show Shorts"))
                    } else {
                        (Icon::ChevronUp, tr(locale, "Hide Shorts"))
                    };
                    if widgets::icon_button(ui, toggle_icon, 16.0, toggle_hint.as_ref()).clicked() {
                        shelf.collapsed = !shelf.collapsed;
                    }
                    if !shelf.collapsed && max_offset > 1.0 {
                        if ui
                            .add_enabled_ui(shelf.offset + 1.0 < max_offset, |ui| {
                                widgets::icon_button(
                                    ui,
                                    Icon::ChevronRight,
                                    16.0,
                                    tr(locale, "Next Shorts").as_ref(),
                                )
                            })
                            .inner
                            .clicked()
                        {
                            shelf.pending_offset = Some((shelf.offset + step).min(max_offset));
                        }
                        if ui
                            .add_enabled_ui(shelf.offset > 1.0, |ui| {
                                widgets::icon_button(
                                    ui,
                                    Icon::ChevronLeft,
                                    16.0,
                                    tr(locale, "Previous Shorts").as_ref(),
                                )
                            })
                            .inner
                            .clicked()
                        {
                            shelf.pending_offset = Some((shelf.offset - step).max(0.0));
                        }
                    }
                });
            });

            if !shelf.collapsed {
                ui.add_space(10.0);
                let mut scroll = egui::ScrollArea::horizontal()
                    .id_salt(shelf_id)
                    .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysHidden)
                    .auto_shrink([false, true]);
                if let Some(target) = shelf.pending_offset.take() {
                    scroll = scroll.horizontal_scroll_offset(target);
                }
                let output = scroll.show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = CARD_GAP;
                        for (offset, video) in shorts.iter().enumerate() {
                            let index = first.map(|first| first + offset);
                            card(ui, state, video, channels, index, actions);
                        }
                    });
                });
                shelf.offset = output.state.clamped_offset().x.clamp(0.0, max_offset);
            }
        });
    ui.ctx().data_mut(|d| d.insert_temp(shelf_id, shelf));
    ui.add_space(20.0);
}

/// Every Short of the results, as many a row as fit.
pub(crate) fn grid(ui: &mut Ui, state: &State, shorts: &[Video], actions: &mut Vec<Action>) {
    let channels = names_channels(shorts.iter());
    let size = card_size(channels);
    let columns = (((ui.available_width() + CARD_GAP) / (size.x + CARD_GAP)) as usize).max(1);
    results::grid(ui, state, columns, Vec::new());
    results::virtual_rows(
        ui,
        size.y,
        shorts.len().div_ceil(columns),
        state.cursor_moved.then_some(state.cursor / columns),
        |ui, row| {
            ui.horizontal_top(|ui| {
                ui.spacing_mut().item_spacing.x = CARD_GAP;
                let start = row * columns;
                for (offset, video) in shorts[start..].iter().take(columns).enumerate() {
                    card(ui, state, video, channels, Some(start + offset), actions);
                }
            });
        },
    );
}

/// A 9:16 card: rounded cropped thumbnail with hairline border, a two-line title
/// clearing the `More` button, optional clickable channel name, and views.
fn card(
    ui: &mut Ui,
    state: &State,
    video: &Video,
    channels: bool,
    index: Option<usize>,
    actions: &mut Vec<Action>,
) {
    let locale = state.settings.language;
    let palette = &state.palette;
    let thumb_w = CARD_WIDTH - 2.0 * CARD_PAD;
    let thumb = vec2(thumb_w, (thumb_w * 16.0 / 9.0).round());
    let (rect, mut response) = ui.allocate_exact_size(card_size(channels), Sense::click());
    let selected = index.is_some_and(|index| state.is_cursor(index));
    if selected && state.cursor_moved {
        response.scroll_to_me(None);
    }
    if !ui.is_rect_visible(rect) {
        return;
    }

    let card_radius = CornerRadius::same(RADIUS + 4);
    widgets::row_fill_radius(ui, palette, rect, &response, selected, card_radius);

    let thumb_rect = Rect::from_min_size(rect.min + vec2(CARD_PAD, CARD_PAD), thumb);
    let thumb_radius = CornerRadius::same(RADIUS);
    ui.painter()
        .rect_filled(thumb_rect, thumb_radius, palette.surface);
    widgets::video_thumbnail(ui, state, video)
        .uv(widgets::short_uv())
        .fit_to_exact_size(thumb)
        .corner_radius(thumb_radius)
        .paint_at(ui, thumb_rect);
    let hairline = widgets::thumbnail_hairline(palette);
    ui.painter().rect_stroke(
        thumb_rect,
        thumb_radius,
        Stroke::new(1.0, hairline),
        egui::StrokeKind::Inside,
    );

    // Leave clearance on the right for the 30x30 `More` button at `rect.right() - 16`.
    let text_w = (thumb.x - 30.0).max(20.0);
    let text_x = thumb_rect.left();
    let painter = ui.painter();
    let mut job = LayoutJob::single_section(
        state.display_title(video).to_owned(),
        egui::TextFormat::simple(theme::semibold(13.5), palette.text),
    );
    job.wrap.max_width = text_w;
    job.wrap.max_rows = 2;
    job.wrap.overflow_character = Some('…');
    let galley = painter.layout_job(job);
    let title_pos = pos2(text_x, thumb_rect.bottom() + 8.0);
    let mut y = title_pos.y + galley.size().y;
    painter.galley(title_pos, galley, palette.text);

    if let Some(channel) = video.channel.as_deref().filter(|c| !c.is_empty()) {
        y += 4.0;
        let mut channel_job = LayoutJob::single_section(
            channel.to_owned(),
            egui::TextFormat::simple(theme::regular(12.0), palette.secondary),
        );
        channel_job.wrap.max_width = text_w;
        channel_job.wrap.max_rows = 1;
        channel_job.wrap.overflow_character = Some('…');
        let channel_galley = painter.layout_job(channel_job);
        let channel_size = channel_galley.size();
        let channel_pos = pos2(text_x, y);
        painter.galley(channel_pos, channel_galley, palette.secondary);
        if video.channel_id.is_some() {
            ui.ctx().data_mut(|d| {
                d.insert_temp(
                    response.id.with("channel-rect"),
                    Rect::from_min_size(channel_pos, channel_size),
                );
            });
        }
        y += channel_size.y;
    }

    if let Some(views) = video.views {
        y += 2.0;
        let mut views_job = LayoutJob::single_section(
            util::views(views, locale),
            egui::TextFormat::simple(theme::regular(12.0), palette.secondary),
        );
        views_job.wrap.max_width = text_w;
        views_job.wrap.max_rows = 1;
        views_job.wrap.overflow_character = Some('…');
        let views_galley = painter.layout_job(views_job);
        painter.galley(pos2(text_x, y), views_galley, palette.secondary);
    }

    if state.dearrow_replacement_title(video).is_some() && !video.title.is_empty() {
        response = response.on_hover_text(trf(
            locale,
            "Original title: {title}",
            &[("title", &video.title)],
        ));
    }
    widgets::video_interactions_at(ui, &response, state, video, index, actions);
}
