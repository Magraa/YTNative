//! The Accounts page's choice of where the profile's For you comes from. It
//! is the setting Home's switch changes too.

use egui::{CornerRadius, Label, RichText, Sense, Stroke, Ui, vec2};

use super::settings::row_text;
use super::widgets;
use ytnative_app::{Action, State, profile_name};
use ytnative_appearance::theme::{self, Palette};
use ytnative_i18n::{format as trf, gettext as tr};

/// The dot beside a choice, with its ring, and the room after it.
const DOT: f32 = 18.0;
const DOT_GAP: f32 = 6.0;

pub(super) fn section(ui: &mut Ui, state: &State, actions: &mut Vec<Action>) {
    let locale = state.settings.language;
    let palette = &state.palette;
    let saved = &state.settings.recommendations;
    // A session being checked at startup is not one to sign in to again.
    let connecting = state.account == ytnative_app::AccountState::SigningIn;
    let account_ready = state.signed_in() || connecting;
    let from_account = account_ready && !saved.prefer_local;
    let mut chosen = None;
    widgets::section(ui, palette, &tr(locale, "Recommendations"), None, |ui| {
        widgets::card(ui, palette, |ui| {
            row_text(
                ui,
                palette,
                "",
                &tr(
                    locale,
                    "Where For you comes from. Each profile remembers its own choice. Likes, the account's playlists and signed-in playback use your Google account with either one.",
                ),
            );
            ui.add_space(12.0);
            ui.add_enabled_ui(account_ready, |ui| {
                let account = state
                    .library
                    .active_account
                    .and_then(|id| state.library.account(id));
                let description = match account.filter(|_| state.signed_in()) {
                    Some(account) => trf(
                        locale,
                        "YouTube's recommendations for “{name}”.",
                        &[("name", &account.name)],
                    ),
                    None => tr(locale, "YouTube's recommendations for your account.").into_owned(),
                };
                let label = tr(locale, "Google account");
                if choice(ui, palette, &label, &description, from_account) {
                    chosen = Some(false);
                }
            });
            if !account_ready {
                // Under the choice's text, and not greyed out with it.
                ui.horizontal_top(|ui| {
                    ui.add_space(DOT + DOT_GAP + ui.spacing().item_spacing.x);
                    ui.vertical(|ui| {
                        note(
                            ui,
                            palette,
                            &tr(locale, "Sign in to a Google account to use this."),
                        );
                    });
                });
            }
            ui.add_space(8.0);
            let name = profile_name(locale, state.library.profile());
            let description = trf(
                locale,
                "Only from what you watched in “{name}” and the topics you chose, even while you are signed in.",
                &[("name", &name)],
            );
            let label = tr(locale, "This YTNative profile");
            if choice(ui, palette, &label, &description, !from_account) {
                chosen = Some(true);
            }
            if from_account {
                ui.add_space(12.0);
                note(
                    ui,
                    palette,
                    &tr(
                        locale,
                        "The topics on Home are greyed out: YouTube chooses these videos, and topics only shape the profile's own recommendations.",
                    ),
                );
            }
        });
    });
    if let Some(prefer_local) = chosen {
        let mut next = saved.clone();
        next.prefer_local = prefer_local;
        actions.push(Action::SetRecommendations(next));
    }
}

/// One of the choices; the whole of it takes the click. Returns whether it
/// was chosen now.
fn choice(ui: &mut Ui, palette: &Palette, label: &str, description: &str, on: bool) -> bool {
    let id = ui.scope_id().with(("recommendation-source", label));
    let fill = ui.painter().add(egui::Shape::Noop);
    let drawn = ui.scope(|ui| {
        // A selectable label would take the click meant for the choice.
        ui.style_mut().interaction.selectable_labels = false;
        ui.horizontal_top(|ui| {
            let (dot, _) = ui.allocate_exact_size(vec2(DOT, 20.0), Sense::hover());
            ui.add_space(DOT_GAP);
            ui.vertical(|ui| row_text(ui, palette, label, description));
            dot
        })
        .inner
    });
    let (dot, drawn) = (drawn.inner, drawn.response.rect.expand2(vec2(6.0, 5.0)));
    let response = ui.interact(drawn, id, Sense::click());
    let enabled = ui.is_enabled();
    response
        .widget_info(|| egui::WidgetInfo::selected(egui::Role::RadioButton, enabled, on, label));
    if enabled && response.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    let hover = widgets::hover_fade(ui, &response);
    let radius = CornerRadius::same(theme::RADIUS_SMALL);
    if hover > 0.0 {
        let color = palette.surface_hover.gamma_multiply(0.5 * hover);
        ui.painter()
            .set(fill, egui::Shape::rect_filled(drawn, radius, color));
    }
    widgets::focus_outline(ui, &response, radius);
    let ring = if on {
        palette.accent
    } else {
        widgets::mix(palette.dim, palette.secondary, hover)
    };
    ui.painter()
        .circle_stroke(dot.center(), DOT / 2.0 - 1.0, Stroke::new(1.5, ring));
    if on {
        ui.painter()
            .circle_filled(dot.center(), DOT / 2.0 - 5.0, palette.accent);
    }
    response.clicked() && !on
}

fn note(ui: &mut Ui, palette: &Palette, text: &str) {
    ui.add(
        Label::new(
            RichText::new(text)
                .font(theme::regular(13.0))
                .color(palette.text),
        )
        .wrap(),
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::profiles::tests::{click, context, draw, find, signed_in};
    use ytnative_app::AccountState;

    const GOOGLE: &str = "Google account";
    const PROFILE: &str = "This YTNative profile";
    const SIGN_IN: &str = "Sign in to a Google account to use this.";

    fn press(state: &State, label: &str) -> Vec<Action> {
        let ctx = context();
        let mut show = |ui: &mut Ui, actions: &mut Vec<Action>| section(ui, state, actions);
        draw(&ctx, 900.0, Vec::new(), &mut show);
        let (_, texts) = draw(&ctx, 900.0, Vec::new(), &mut show);
        let [down, up] = click(find(&texts, label, 0));
        draw(&ctx, 900.0, down, &mut show);
        draw(&ctx, 900.0, up, &mut show).0
    }

    fn shows(state: &State, wanted: &str) -> bool {
        let (_, texts) = draw(&context(), 900.0, Vec::new(), |ui, actions| {
            section(ui, state, actions);
        });
        texts.iter().any(|(text, _)| text.starts_with(wanted))
    }

    fn chooses(state: &State, prefer_local: bool) -> Vec<Action> {
        let mut next = state.settings.recommendations.clone();
        next.prefer_local = prefer_local;
        vec![Action::SetRecommendations(next)]
    }

    #[test]
    fn signed_in_either_source_can_be_chosen_and_nothing_else_changes() {
        let mut state = signed_in("Work");
        state.settings.recommendations.interests = "physics".into();
        assert!(shows(&state, "YouTube's recommendations for “Work”."));
        assert!(shows(&state, "The topics on Home are greyed out"));
        assert_eq!(press(&state, GOOGLE), [], "it is chosen already");
        assert_eq!(press(&state, PROFILE), chooses(&state, true));

        state.settings.recommendations.prefer_local = true;
        assert!(!shows(&state, "The topics on Home are greyed out"));
        assert_eq!(press(&state, PROFILE), []);
        assert_eq!(press(&state, GOOGLE), chooses(&state, false));
        assert!(!shows(&state, SIGN_IN));
    }

    #[test]
    fn signed_out_only_the_profile_works_and_a_note_says_so() {
        for account in [
            AccountState::SignedOut,
            AccountState::Failed("expired".into()),
        ] {
            let state = State {
                account,
                ..State::default()
            };
            assert!(shows(&state, SIGN_IN));
            assert!(!shows(&state, "The topics on Home are greyed out"));
            assert_eq!(press(&state, GOOGLE), []);
            assert_eq!(press(&state, PROFILE), []);
        }
        // A session still being checked is not signed out.
        let state = State {
            account: AccountState::SigningIn,
            ..State::default()
        };
        assert!(!shows(&state, SIGN_IN));
    }

    #[test]
    fn everything_fits_a_narrow_window() {
        let mut state = signed_in(&"Account ".repeat(6));
        state.library.rename_profile(1, &"Study ".repeat(6));
        for account in [AccountState::SignedIn(1), AccountState::SignedOut] {
            state.account = account;
            let ctx = context();
            for _ in 0..2 {
                let (_, texts) = draw(&ctx, 360.0, Vec::new(), |ui, actions| {
                    section(ui, &state, actions);
                });
                for (text, rect) in texts {
                    assert!(
                        rect.left() >= 0.0 && rect.right() <= 360.0,
                        "{text:?} at {rect:?}"
                    );
                }
            }
        }
    }
}
