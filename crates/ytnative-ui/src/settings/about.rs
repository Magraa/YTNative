//! The About settings group: the version, where the licence notices are, and
//! the changelog's notes.

use egui::{CornerRadius, RichText, Ui};
use ytnative_i18n::{format as trf, gettext as tr};

use super::setting_row;
use crate::widgets;
use ytnative_app::{Action, State};
use ytnative_appearance::theme;
use ytnative_desktop::release;

/// The About group: the installed version and its notes.
pub(super) fn about(ui: &mut Ui, state: &State, actions: &mut Vec<Action>) {
    let locale = state.settings.language;
    let palette = &state.palette;
    widgets::section(ui, palette, &tr(locale, "About"), None, |ui| {
        widgets::card(ui, palette, |ui| {
            setting_row(
                ui,
                palette,
                &trf(
                    locale,
                    "YTNative {version}",
                    &[("version", release::CURRENT_VERSION)],
                ),
                &tr(
                    locale,
                    "Unofficial native desktop client for YouTube (GPL-3.0-only, see NOTICE.md). Not affiliated with YouTube or Google.",
                ),
                0.0,
                |_| {},
            );

            if state.full_changelog_open {
                let notes = release::bundled_changelog_for(release::CURRENT_VERSION);
                if !notes.is_empty() {
                    ui.add_space(14.0);
                    let inner = widgets::on_card(palette);
                    egui::Frame::new()
                        .fill(inner.surface)
                        .corner_radius(CornerRadius::same(theme::RADIUS_SMALL))
                        .inner_margin(egui::Margin::same(12))
                        .show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            ui.label(
                                RichText::new(trf(
                                    locale,
                                    "What changed in v{version} (Changelog)",
                                    &[("version", release::CURRENT_VERSION)],
                                ))
                                .font(theme::semibold(13.5))
                                .color(palette.text),
                            );
                            ui.add_space(6.0);
                            ui.add(
                                egui::Label::new(
                                    RichText::new(notes)
                                        .font(theme::regular(13.0))
                                        .color(palette.secondary),
                                )
                                .wrap(),
                            );
                        });
                }
            }

            ui.add_space(12.0);
            let toggle_label = if state.full_changelog_open {
                tr(locale, "Hide changelog")
            } else {
                tr(locale, "View changelog")
            };
            if widgets::button(
                ui,
                &widgets::on_card(palette),
                &toggle_label,
                widgets::ButtonStyle::Normal,
            )
            .clicked()
            {
                actions.push(Action::ToggleFullChangelog);
            }
        });
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn about_shows_the_version_its_notes_and_where_the_notices_are() {
        let ctx = egui::Context::default();
        theme::install_fonts(&ctx);
        let labels = |state: &State| -> Vec<String> {
            let mut output = ctx.run_ui(
                egui::RawInput {
                    screen_rect: Some(egui::Rect::from_min_size(
                        egui::Pos2::ZERO,
                        egui::vec2(900.0, 800.0),
                    )),
                    ..Default::default()
                },
                |ui| about(ui, state, &mut Vec::new()),
            );
            output.textures_delta.clear();
            output
                .shapes
                .iter()
                .filter_map(|shape| match &shape.shape {
                    egui::Shape::Text(text) => Some(text.galley.text().to_owned()),
                    _ => None,
                })
                .collect()
        };
        let mut state = State::default();
        let closed = labels(&state);
        assert!(closed.contains(&format!("YTNative {}", release::CURRENT_VERSION)));
        assert!(closed.iter().any(|label| label.contains("NOTICE.md")));
        assert!(!closed.iter().any(|label| label.contains("(Changelog)")));
        state.full_changelog_open = true;
        assert!(
            labels(&state)
                .iter()
                .any(|label| label.contains("(Changelog)"))
        );
    }
}
