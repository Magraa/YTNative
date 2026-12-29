//! Profiles: their part of the Accounts page, and the top bar's button that
//! switches between them.

use egui::{Label, Rect, RichText, Sense, Ui, vec2};

use super::account::{active_pill, field};
use super::settings::{row, row_text, switch_row};
use super::widgets::{self, ButtonStyle};
use ytnative_app::{Action, ProfileAction, State, profile_name};
use ytnative_appearance::theme;
use ytnative_core::model::View;
use ytnative_i18n::{format as trf, gettext as tr};
use ytnative_storage::library::{PROFILES_LIMIT, Profile};

/// The room a profile's row keeps at its right for its actions.
const ACTIONS_WIDTH: f32 = 300.0;
/// The room the last row keeps for the new profile's name and Create.
const CREATE_WIDTH: f32 = 320.0;
/// The avatar in the top bar's button.
const BUTTON_AVATAR: f32 = 24.0;

fn push(actions: &mut Vec<Action>, action: ProfileAction) {
    actions.push(Action::Profile(action));
}

/// The profiles in a card, one row each, and a row to make another.
pub(super) fn section(ui: &mut Ui, state: &State, actions: &mut Vec<Action>) {
    let locale = state.settings.language;
    let palette = &state.palette;
    widgets::section(ui, palette, &tr(locale, "Profiles"), None, |ui| {
        widgets::card(ui, palette, |ui| {
            row_text(
                ui,
                palette,
                "",
                &tr(
                    locale,
                    "Keep different things apart, for example one profile to study and one for music. Each has its own subscriptions, history, playlists and For you, and needs no account. When you sign in, the account belongs to the profile in use.",
                ),
            );
            for profile in state.library.profiles() {
                ui.add_space(12.0);
                profile_row(ui, state, profile, actions);
            }
            ui.add_space(12.0);
            create_row(ui, state, actions);
            keep_account_row(ui, state, actions);
        });
    });
}

fn profile_row(ui: &mut Ui, state: &State, profile: &Profile, actions: &mut Vec<Action>) {
    let locale = state.settings.language;
    let palette = &state.palette;
    let raised = widgets::on_card(palette);
    let name = profile_name(locale, profile);
    let in_use = state.library.profile().id == profile.id;
    let removing = !in_use && state.profile_form.removing == Some(profile.id);
    let mut renamed = Vec::new();
    row(
        ui,
        ACTIONS_WIDTH,
        |ui| {
            ui.horizontal(|ui| {
                let (rect, _) = ui.allocate_exact_size(vec2(40.0, 40.0), Sense::hover());
                widgets::avatar(ui, palette, None, &name, rect);
                ui.add_space(4.0);
                ui.vertical(|ui| {
                    if let Some((renaming, text)) = &state.profile_form.renaming
                        && *renaming == profile.id
                    {
                        rename_field(ui, state, profile.id, text, &mut renamed);
                    } else {
                        ui.horizontal_wrapped(|ui| {
                            ui.label(
                                RichText::new(name.as_ref())
                                    .font(theme::semibold(14.0))
                                    .color(palette.text),
                            );
                            if in_use {
                                active_pill(ui, palette, locale);
                            }
                        });
                    }
                    if removing {
                        let question = trf(
                            locale,
                            "Remove “{name}” with its subscriptions, history and playlists?",
                            &[("name", &name)],
                        );
                        ui.add(
                            Label::new(
                                RichText::new(question)
                                    .font(theme::medium(14.0))
                                    .color(palette.red),
                            )
                            .wrap(),
                        );
                    }
                });
            });
        },
        |ui| {
            // Added right to left.
            let button = |ui: &mut Ui, label: &'static str, style| {
                widgets::button(ui, &raised, &tr(locale, label), style).clicked()
            };
            if removing {
                if button(ui, "Remove", ButtonStyle::Primary) {
                    push(actions, ProfileAction::Remove(profile.id));
                }
                if button(ui, "Cancel", ButtonStyle::Normal) {
                    push(actions, ProfileAction::SetRemoving(None));
                }
                return;
            }
            if !in_use {
                if button(ui, "Switch", ButtonStyle::Primary) {
                    push(actions, ProfileAction::Switch(profile.id));
                }
                if button(ui, "Remove", ButtonStyle::Normal) {
                    push(actions, ProfileAction::SetRemoving(Some(profile.id)));
                }
            }
            if button(ui, "Rename", ButtonStyle::Normal) {
                let renaming = Some((profile.id, name.to_string()));
                push(actions, ProfileAction::SetRenaming(renaming));
            }
        },
    );
    actions.append(&mut renamed);
}

/// Enter or leaving the field renames, Escape does not.
fn rename_field(ui: &mut Ui, state: &State, id: u32, text: &str, actions: &mut Vec<Action>) {
    let mut name = text.to_owned();
    let field = field(
        ui,
        &state.palette,
        &mut name,
        &tr(state.settings.language, "Profile name"),
        egui::Id::unique("rename profile"),
        180.0_f32.min(ui.available_width()),
    );
    let escape = ui.input(|input| input.key_pressed(egui::Key::Escape));
    if escape && (field.has_focus() || field.lost_focus()) {
        push(actions, ProfileAction::SetRenaming(None));
    } else if field.lost_focus() {
        push(actions, ProfileAction::Rename { id, name });
    } else if field.changed() {
        push(actions, ProfileAction::SetRenaming(Some((id, name))));
    }
}

fn create_row(ui: &mut Ui, state: &State, actions: &mut Vec<Action>) {
    let locale = state.settings.language;
    let palette = &state.palette;
    let raised = widgets::on_card(palette);
    if !state.library.can_add_profile() {
        let limit = PROFILES_LIMIT.to_string();
        let full = trf(
            locale,
            "You can have up to {count} profiles.",
            &[("count", &limit)],
        );
        row_text(ui, palette, "", &full);
        return;
    }
    let typed = state.profile_form.new_name.trim();
    let taken = state.library.profile_name_taken(typed, None);
    row(
        ui,
        CREATE_WIDTH,
        |ui| {
            let (text, color) = if taken {
                ("Another profile has this name.", palette.red)
            } else {
                ("A new profile starts empty.", palette.secondary)
            };
            row_text(ui, palette, &tr(locale, "New profile"), "");
            ui.add(
                Label::new(
                    RichText::new(tr(locale, text))
                        .font(theme::regular(13.0))
                        .color(color),
                )
                .wrap(),
            );
        },
        |ui| {
            let ready = !typed.is_empty() && !taken;
            let create = ui
                .add_enabled_ui(ready, |ui| {
                    let label = tr(locale, "Create");
                    widgets::button(ui, &raised, &label, ButtonStyle::Primary).clicked()
                })
                .inner;
            let mut name = state.profile_form.new_name.clone();
            let field = field(
                ui,
                palette,
                &mut name,
                &tr(locale, "Profile name"),
                egui::Id::unique("new profile"),
                200.0_f32.min(ui.available_width()),
            );
            if field.changed() {
                push(actions, ProfileAction::SetNewName(name));
            }
            let entered =
                field.lost_focus() && ui.input(|input| input.key_pressed(egui::Key::Enter));
            if ready && (create || entered) {
                push(actions, ProfileAction::Add);
            }
        },
    );
}

/// While signed in, whether the new profile uses the account too.
fn keep_account_row(ui: &mut Ui, state: &State, actions: &mut Vec<Action>) {
    let account = state
        .library
        .active_account
        .and_then(|id| state.library.account(id));
    let Some(account) = account.filter(|_| state.signed_in() && state.library.can_add_profile())
    else {
        return;
    };
    let locale = state.settings.language;
    let keep = !state.profile_form.signed_out;
    let label = trf(
        locale,
        "Keep using “{name}” in the new profile",
        &[("name", &account.name)],
    );
    ui.add_space(12.0);
    if switch_row(
        ui,
        &state.palette,
        &label,
        &tr(
            locale,
            "Its For you starts on “This YTNative profile”. When off, the new profile starts signed out.",
        ),
        keep,
        &label,
    ) {
        push(actions, ProfileAction::SetKeepAccount(!keep));
    }
}

/// Whether the top bar has the button: with one profile there is nothing to
/// switch.
pub(super) fn in_top_bar(state: &State) -> bool {
    state.library.has_profiles()
}

/// The profile in use, by its initial; its menu switches to the others.
pub(super) fn top_bar_button(ui: &mut Ui, state: &State, actions: &mut Vec<Action>) {
    if !in_top_bar(state) {
        return;
    }
    let locale = state.settings.language;
    let palette = &state.palette;
    let current = profile_name(locale, state.library.profile());
    let hint = trf(locale, "Profile: {name}", &[("name", &current)]);
    let (rect, response) = ui.allocate_exact_size(vec2(32.0, 32.0), Sense::click());
    response.widget_info(|| {
        egui::WidgetInfo::labeled(egui::Role::Button, ui.is_enabled(), hint.as_str())
    });
    let avatar = Rect::from_center_size(rect.center(), vec2(BUTTON_AVATAR, BUTTON_AVATAR));
    widgets::avatar(ui, palette, None, &current, avatar);
    if response.hovered() || response.has_focus() {
        ui.painter().circle_stroke(
            rect.center(),
            BUTTON_AVATAR / 2.0 + 2.0,
            egui::Stroke::new(1.5, palette.accent),
        );
    }
    let response = response.on_hover_cursor(egui::CursorIcon::PointingHand);
    egui::Popup::menu(&response).show(|ui| {
        for profile in state.library.profiles() {
            let in_use = profile.id == state.library.profile().id;
            if ui
                .selectable_label(in_use, profile_name(locale, profile))
                .clicked()
            {
                if !in_use {
                    push(actions, ProfileAction::Switch(profile.id));
                }
                ui.close();
            }
        }
        ui.separator();
        if ui.button(tr(locale, "Manage profiles")).clicked() {
            actions.push(Action::Navigate(View::Account));
            ui.close();
        }
    });
    if !egui::Popup::is_any_open(ui.ctx()) {
        response.on_hover_text(hint);
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    pub(crate) fn draw(
        ctx: &egui::Context,
        width: f32,
        events: Vec<egui::Event>,
        mut add: impl FnMut(&mut Ui, &mut Vec<Action>),
    ) -> (Vec<Action>, Vec<(String, egui::Rect)>) {
        let mut actions = Vec::new();
        let mut output = ctx.run_ui(
            egui::RawInput {
                screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, vec2(width, 900.0))),
                events,
                ..Default::default()
            },
            |ui| add(ui, &mut actions),
        );
        output.textures_delta.clear();
        let texts = output
            .shapes
            .iter()
            .filter_map(|shape| match &shape.shape {
                egui::Shape::Text(text) => Some((
                    text.galley.text().to_owned(),
                    Rect::from_min_size(text.pos, text.galley.size()),
                )),
                _ => None,
            })
            .collect();
        (actions, texts)
    }

    pub(crate) fn click(at: egui::Pos2) -> [Vec<egui::Event>; 2] {
        [true, false].map(|pressed| {
            vec![
                egui::Event::PointerMoved(at),
                egui::Event::PointerButton {
                    pos: at,
                    button: egui::PointerButton::Primary,
                    pressed,
                    modifiers: egui::Modifiers::NONE,
                },
            ]
        })
    }

    pub(crate) fn find(texts: &[(String, Rect)], label: &str, nth: usize) -> egui::Pos2 {
        texts
            .iter()
            .filter(|(text, _)| text == label)
            .nth(nth)
            .unwrap_or_else(|| panic!("no {label:?} ({nth}) in {texts:?}"))
            .1
            .center()
    }

    pub(crate) fn context() -> egui::Context {
        let ctx = egui::Context::default();
        theme::install_fonts(&ctx);
        ctx
    }

    fn press(ctx: &egui::Context, state: &State, label: &str, nth: usize) -> Vec<Action> {
        let mut show = |ui: &mut Ui, actions: &mut Vec<Action>| section(ui, state, actions);
        draw(ctx, 900.0, Vec::new(), &mut show);
        let (_, texts) = draw(ctx, 900.0, Vec::new(), &mut show);
        let [down, up] = click(find(&texts, label, nth));
        draw(ctx, 900.0, down, &mut show);
        draw(ctx, 900.0, up, &mut show).0
    }

    #[test]
    fn profiles_are_made_switched_and_removed_after_a_question() {
        let mut state = State::default();
        let profile = |action| vec![Action::Profile(action)];
        // Alone, the first one can only be renamed.
        let ctx = context();
        let (_, texts) = draw(&ctx, 900.0, Vec::new(), |ui, actions| {
            section(ui, &state, actions);
        });
        find(&texts, "Main profile", 0);
        find(&texts, "Active", 0);
        assert!(
            texts
                .iter()
                .all(|(text, _)| text != "Remove" && text != "Switch")
        );

        assert_eq!(press(&context(), &state, "Create", 0), []);
        state.profile_form.new_name = "Music".into();
        assert_eq!(
            press(&context(), &state, "Create", 0),
            profile(ProfileAction::Add)
        );
        let music = state.library.add_profile("Music").unwrap();
        assert_eq!(
            press(&context(), &state, "Create", 0),
            [],
            "the name is taken"
        );
        assert_eq!(
            press(&context(), &state, "Switch", 0),
            profile(ProfileAction::Switch(music))
        );
        assert_eq!(
            press(&context(), &state, "Remove", 0),
            profile(ProfileAction::SetRemoving(Some(music)))
        );
        assert_eq!(
            press(&context(), &state, "Rename", 1),
            profile(ProfileAction::SetRenaming(Some((music, "Music".into()))))
        );
        state.profile_form.removing = Some(music);
        assert_eq!(
            press(&context(), &state, "Remove", 0),
            profile(ProfileAction::Remove(music))
        );
        assert_eq!(
            press(&context(), &state, "Cancel", 0),
            profile(ProfileAction::SetRemoving(None))
        );
    }

    /// Signed in to the account 1, which has this name.
    pub(crate) fn signed_in(name: &str) -> State {
        let mut state = State {
            account: ytnative_app::AccountState::SignedIn(1),
            ..State::default()
        };
        state
            .library
            .accounts
            .push(ytnative_storage::library::Account {
                id: 1,
                name: name.into(),
                source: ytnative_core::model::AccountSource::File,
            });
        state.library.active_account = Some(1);
        state
    }

    #[test]
    fn a_new_profile_keeps_the_account_unless_told_not_to() {
        const KEEP: &str = "Keep using “Work” in the new profile";
        let mut state = signed_in("Work");
        for signed_out in [false, true] {
            state.profile_form.signed_out = signed_out;
            assert_eq!(
                press(&context(), &state, KEEP, 0),
                [Action::Profile(ProfileAction::SetKeepAccount(signed_out))]
            );
        }
        // Signed out there is no account to keep.
        state.account = ytnative_app::AccountState::SignedOut;
        let (_, texts) = draw(&context(), 900.0, Vec::new(), |ui, actions| {
            section(ui, &state, actions);
        });
        assert!(texts.iter().all(|(text, _)| text != KEEP));
    }

    #[test]
    fn everything_fits_a_narrow_window() {
        let mut state = signed_in(&"Account ".repeat(6));
        let music = state.library.add_profile(&"Music ".repeat(6)).unwrap();
        for removing in [None, Some(music)] {
            state.profile_form.removing = removing;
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

    #[test]
    fn the_top_bar_switches_once_there_is_another_profile() {
        let mut state = State::default();
        let ctx = context();
        let (_, texts) = draw(&ctx, 400.0, Vec::new(), |ui, actions| {
            top_bar_button(ui, &state, actions);
        });
        assert!(texts.is_empty(), "nothing to switch: {texts:?}");

        let music = state.library.add_profile("Music").unwrap();
        let mut show = |ui: &mut Ui, actions: &mut Vec<Action>| top_bar_button(ui, &state, actions);
        let (_, texts) = draw(&ctx, 400.0, Vec::new(), &mut show);
        let [down, up] = click(find(&texts, "M", 0));
        draw(&ctx, 400.0, down, &mut show);
        draw(&ctx, 400.0, up, &mut show);
        let (_, texts) = draw(&ctx, 400.0, Vec::new(), &mut show);
        find(&texts, "Main profile", 0);
        find(&texts, "Manage profiles", 0);
        let [down, up] = click(find(&texts, "Music", 0));
        draw(&ctx, 400.0, down, &mut show);
        assert_eq!(
            draw(&ctx, 400.0, up, &mut show).0,
            [Action::Profile(ProfileAction::Switch(music))]
        );
    }
}
