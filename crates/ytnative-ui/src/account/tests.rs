use super::*;
use ytnative_core::model::AccountSource;
use ytnative_storage::account::BrowserProfile;

#[test]
fn account_row_actions_fit_narrow_window_in_every_state() {
    for mode in ["normal", "renaming", "removing"] {
        let ctx = egui::Context::default();
        ctx.enable_accesskit();
        ytnative_appearance::theme::install_fonts(&ctx);
        let account = Account {
            id: 1,
            name: "Ana".into(),
            source: AccountSource::File,
        };
        let mut state = State {
            account: AccountState::SignedIn(1),
            ..State::default()
        };
        if mode == "renaming" {
            state.renaming = Some((1, account.name.clone()));
        }
        if mode == "removing" {
            state.removing = Some(1);
        }
        let mut output = ctx.run_ui(
            egui::RawInput {
                screen_rect: Some(Rect::from_min_size(pos2(0.0, 0.0), vec2(336.0, 700.0))),
                ..Default::default()
            },
            |ui| account_row(ui, &state, &account, &mut Vec::new()),
        );
        output.textures_delta.clear();
        let identity_bottom = output
            .shapes
            .iter()
            .find_map(|shape| match &shape.shape {
                egui::Shape::Text(text) if text.galley.text() == "a cookies.txt file" => {
                    Some(text.pos.y + text.galley.size().y)
                }
                _ => None,
            })
            .expect("account source is visible");
        let tree = output
            .platform_output
            .accesskit_update
            .expect("accessibility tree");
        let labels: &[&str] = if mode == "removing" {
            &["Cancel", "Remove"]
        } else {
            &["Rename", "Remove", "Sign out"]
        };
        for label in labels {
            let node = tree
                .nodes
                .iter()
                .find(|(_, node)| node.label() == Some(*label))
                .unwrap_or_else(|| panic!("missing {mode} {label}"));
            let bounds = node.1.bounds().expect("button bounds");
            assert!(
                bounds.x0 >= 0.0 && bounds.x1 <= 336.0,
                "{mode} {label} outside window: {bounds:?}"
            );
            assert!(
                bounds.y0 >= f64::from(identity_bottom),
                "{mode} {label} overlaps account identity: {bounds:?}"
            );
        }
    }
}

#[test]
fn add_account_form_text_fits_narrow_window() {
    let ctx = egui::Context::default();
    ytnative_appearance::theme::install_fonts(&ctx);
    let state = State::default();
    let mut output = ctx.run_ui(
        egui::RawInput {
            screen_rect: Some(Rect::from_min_size(pos2(0.0, 0.0), vec2(360.0, 2000.0))),
            ..Default::default()
        },
        |ui| show(ui, &state, &mut Vec::new()),
    );
    output.textures_delta.clear();
    let mut cookie_note_found = false;
    for shape in &output.shapes {
        if let egui::Shape::Text(text) = &shape.shape {
            cookie_note_found |= text
                .galley
                .text()
                .contains("Helps preserve your browser session");
            assert!(
                text.pos.x >= 0.0 && text.pos.x + text.galley.size().x <= 360.0,
                "text outside narrow window: {:?}",
                text.galley.text()
            );
        }
    }
    assert!(cookie_note_found, "cookies instructions should be shown");
}

#[test]
fn rename_keeps_a_draft_until_enter_and_escape_cancels() {
    let ctx = egui::Context::default();
    ytnative_appearance::theme::install_fonts(&ctx);
    let account = Account {
        id: 1,
        name: "Ana".into(),
        source: AccountSource::File,
    };
    let mut state = State {
        renaming: Some((1, account.name.clone())),
        ..State::default()
    };
    ctx.memory_mut(|memory| memory.request_focus(egui::Id::unique("rename account")));
    let frame = |state: &mut State, events| {
        let mut actions = Vec::new();
        let mut output = ctx.run_ui(
            egui::RawInput {
                screen_rect: Some(Rect::from_min_size(pos2(0.0, 0.0), vec2(900.0, 400.0))),
                events,
                ..Default::default()
            },
            |ui| account_row(ui, state, &account, &mut actions),
        );
        output.textures_delta.clear();
        actions
    };
    assert!(frame(&mut state, vec![]).is_empty());
    for character in ["x", "y"] {
        let actions = frame(&mut state, vec![egui::Event::Text(character.into())]);
        let [Action::SetRenameDraft { id: 1, name }] = actions.as_slice() else {
            panic!("typing must update only the draft: {actions:?}");
        };
        state.renaming = Some((1, name.clone()));
    }
    let draft = state.renaming.as_ref().expect("still editing").1.clone();
    assert!(draft.contains('x') && draft.contains('y'));
    let key = |key| egui::Event::Key {
        key,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: egui::Modifiers::NONE,
    };
    assert_eq!(
        frame(&mut state, vec![key(egui::Key::Enter)]),
        vec![Action::RenameAccount { id: 1, name: draft }]
    );

    state.renaming = Some((1, "discard me".into()));
    ctx.memory_mut(|memory| memory.request_focus(egui::Id::unique("rename account")));
    frame(&mut state, vec![]);
    assert_eq!(
        frame(&mut state, vec![key(egui::Key::Escape)]),
        vec![Action::RenameAccount {
            id: 1,
            name: String::new(),
        }]
    );
}

/// The form with profiles found, one already added, and Advanced open
/// lays out without a NaN or a negative rect.
#[test]
fn the_accounts_page_draws_the_profiles_found() {
    let profile = |browser, folder: Option<&str>, name: &str, email: Option<&str>| BrowserProfile {
        browser,
        profile: folder.map(str::to_owned),
        name: name.to_owned(),
        email: email.map(str::to_owned),
        window: false,
    };
    let mut state = State {
        browsers: vec!["chromium", "firefox"],
        browser: "chromium".to_owned(),
        browser_profiles: vec![
            profile("chromium", None, "Person 1", Some("ana@example.com")),
            profile(
                "firefox",
                Some("x.default-release"),
                "default-release",
                None,
            ),
        ],
        ..State::default()
    };
    state.library.accounts.push(Account {
        id: 1,
        name: "ana".to_owned(),
        source: AccountSource::Browser("chromium".to_owned()),
    });
    let ctx = egui::Context::default();
    ytnative_appearance::theme::install_fonts(&ctx);
    for (width, advanced) in [(1200.0, false), (420.0, true)] {
        state.account_advanced = advanced;
        let input = egui::RawInput {
            screen_rect: Some(Rect::from_min_size(pos2(0.0, 0.0), vec2(width, 1400.0))),
            ..Default::default()
        };
        for _ in 0..2 {
            let mut output = ctx.run_ui(input.clone(), |ui| {
                let mut actions = Vec::new();
                show(ui, &state, &mut actions);
            });
            output.textures_delta.clear();
        }
    }
}

/// Each profile's Sign in button sits inside the centred column and, while
/// the window has room, on the profile's own line at the column's right
/// edge, as a settings row's control does.
#[test]
fn profile_sign_in_buttons_stay_aligned_and_inside_the_page() {
    let state = State {
        browsers: vec!["chromium"],
        browser: "chromium".to_owned(),
        browser_profiles: vec![BrowserProfile {
            browser: "chromium",
            profile: None,
            name: "Person 1".to_owned(),
            email: Some("ana@example.com".to_owned()),
            window: false,
        }],
        ..State::default()
    };
    for width in [480.0_f32, 960.0, 1280.0] {
        let ctx = egui::Context::default();
        ctx.enable_accesskit();
        ytnative_appearance::theme::install_fonts(&ctx);
        let mut output = ctx.run_ui(
            egui::RawInput {
                screen_rect: Some(Rect::from_min_size(pos2(0.0, 0.0), vec2(width, 1400.0))),
                ..Default::default()
            },
            |ui| show(ui, &state, &mut Vec::new()),
        );
        output.textures_delta.clear();
        let title = output
            .shapes
            .iter()
            .find_map(|shape| match &shape.shape {
                egui::Shape::Text(text) if text.galley.text() == "Person 1" => {
                    Some(text.pos.y..text.pos.y + text.galley.size().y)
                }
                _ => None,
            })
            .expect("profile name is visible");
        let tree = output
            .platform_output
            .accesskit_update
            .expect("accessibility tree");
        let bounds = tree
            .nodes
            .iter()
            .find(|(_, node)| node.label() == Some("Sign in"))
            .expect("Sign in button")
            .1
            .bounds()
            .expect("button bounds");
        let column_left =
            24.0 + settings::centered_left(width - 48.0, settings::WIDTH.min(width - 48.0));
        let column_right = column_left + settings::WIDTH.min(width - 48.0);
        assert!(
            bounds.x0 >= f64::from(column_left) && bounds.x1 <= f64::from(column_right),
            "{width}: Sign in outside the column: {bounds:?}"
        );
        if width >= 960.0 {
            let centre = (bounds.y0 + bounds.y1) as f32 / 2.0;
            assert!(
                title.start - 8.0 <= centre && centre <= title.end + 24.0,
                "{width}: Sign in is not on the profile's line: {bounds:?} vs {title:?}"
            );
            let card_pad = f64::from(state.settings.interface_style.spec().card_margin);
            assert!(
                bounds.x1 >= f64::from(column_right) - card_pad - 1.0,
                "{width}: Sign in is not at the column's right edge: {bounds:?}"
            );
        }
    }
}

/// What the page shows and answers, by the labels a screen reader gets.
fn labels_and_actions(state: &State, press: Option<&str>) -> (Vec<String>, Vec<Action>) {
    let ctx = egui::Context::default();
    ctx.enable_accesskit();
    ytnative_appearance::theme::install_fonts(&ctx);
    let mut actions = Vec::new();
    let mut labels = Vec::new();
    let mut events = Vec::new();
    // The first frame places the button, the second presses it.
    for _ in 0..2 {
        actions.clear();
        labels.clear();
        let mut output = ctx.run_ui(
            egui::RawInput {
                screen_rect: Some(Rect::from_min_size(pos2(0.0, 0.0), vec2(960.0, 1600.0))),
                events: std::mem::take(&mut events),
                ..Default::default()
            },
            |ui| show(ui, state, &mut actions),
        );
        output.textures_delta.clear();
        let tree = output.platform_output.accesskit_update.unwrap();
        for (_, node) in &tree.nodes {
            let Some(label) = node.label().or(node.value()) else {
                continue;
            };
            labels.push(label.to_owned());
            if press == Some(label)
                && let Some(bounds) = node.bounds()
            {
                let at = pos2(
                    (bounds.x0 + bounds.x1) as f32 / 2.0,
                    (bounds.y0 + bounds.y1) as f32 / 2.0,
                );
                events = vec![egui::Event::PointerMoved(at)];
                events.extend([true, false].map(|pressed| egui::Event::PointerButton {
                    pos: at,
                    button: egui::PointerButton::Primary,
                    pressed,
                    modifiers: egui::Modifiers::NONE,
                }));
            }
        }
    }
    (labels, actions)
}

fn sealed_browser() -> State {
    State {
        browsers: vec!["chrome"],
        browser: "chrome".to_owned(),
        browser_profiles: vec![BrowserProfile {
            browser: "chrome",
            profile: None,
            name: String::new(),
            email: None,
            window: true,
        }],
        ..State::default()
    }
}

#[test]
fn the_browser_section_folds_from_its_heading() {
    let mut state = sealed_browser();
    let shows = |labels: &[String], text: &str| labels.iter().any(|label| label == text);
    let (labels, actions) = labels_and_actions(&state, Some("Sign in with your browser"));
    assert!(shows(&labels, "Another browser or profile"));
    assert_eq!(actions, [Action::ToggleBrowserSignIn]);
    state.settings.browser_sign_in_open = false;
    let (labels, actions) = labels_and_actions(&state, Some("Sign in with your browser"));
    assert!(!shows(&labels, "Another browser or profile"));
    assert!(!shows(&labels, "Sign in"));
    assert!(
        shows(&labels, "Or a cookies.txt file"),
        "the rest stays in sight"
    );
    assert_eq!(actions, [Action::ToggleBrowserSignIn]);
}

#[test]
fn a_sealed_browser_waits_for_its_window_and_says_why_it_failed() {
    let mut state = sealed_browser();
    let (labels, actions) = labels_and_actions(&state, Some("Sign in"));
    assert!(labels.contains(&"Opens a separate window to sign in".to_owned()));
    assert_eq!(actions, [Action::AddAccountProfile(0)]);

    state.sign_in_window = SignInWindow::Open {
        browser: "chrome".to_owned(),
        account: None,
    };
    let (labels, actions) = labels_and_actions(&state, Some("Cancel"));
    assert!(!labels.contains(&"Sign in".to_owned()));
    assert_eq!(actions, [Action::CancelSignInWindow]);

    state.sign_in_window = SignInWindow::Failed {
        browser: "chrome".to_owned(),
        error: ytnative_core::privacy::WINDOW_SIGNED_OUT.to_owned(),
    };
    let (labels, actions) = labels_and_actions(&state, Some("Sign in"));
    assert!(labels.contains(&ytnative_core::privacy::WINDOW_SIGNED_OUT.to_owned()));
    assert_eq!(actions, [Action::AddAccountProfile(0)]);
}

#[test]
fn an_expired_window_account_offers_to_sign_in_again() {
    let mut state = sealed_browser();
    state.library.accounts.push(Account {
        id: 4,
        name: "Ana".to_owned(),
        source: AccountSource::Window("chrome".to_owned()),
    });
    let (labels, _) = labels_and_actions(&state, None);
    assert!(labels.contains(&"Switch".to_owned()));
    state.expired_account = Some(4);
    let (_, actions) = labels_and_actions(&state, Some("Sign in again"));
    assert_eq!(actions, [Action::SignInAgain(4)]);
}

#[test]
fn a_signed_in_account_that_cannot_play_videos_offers_to_sign_in_again_too() {
    let mut state = sealed_browser();
    state.library.accounts.push(Account {
        id: 4,
        name: "Ana".to_owned(),
        source: AccountSource::Window("chrome".to_owned()),
    });
    state.account = AccountState::SignedIn(4);
    let (labels, _) = labels_and_actions(&state, None);
    assert!(!labels.contains(&"Sign in again".to_owned()));
    state.expired_account = Some(4);
    let (labels, actions) = labels_and_actions(&state, Some("Sign in again"));
    assert_eq!(actions, [Action::SignInAgain(4)]);
    assert!(labels.contains(&"Sign out".to_owned()));
    assert!(!labels.contains(&"Switch".to_owned()));
}
