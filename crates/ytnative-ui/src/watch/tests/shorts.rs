use super::*;
use ytnative_app::ShortSlide;

fn short(id: &str, title: &str) -> Video {
    Video {
        short: true,
        title: title.to_owned(),
        channel: Some(format!("{title} channel")),
        channel_id: Some("UCx".to_owned()),
        ..Video::from_id(id.to_owned())
    }
}

fn frame(
    ctx: &egui::Context,
    state: &mut State,
    time: f64,
    events: Vec<egui::Event>,
    actions: &mut Vec<Action>,
) -> egui::FullOutput {
    let screen = Rect::from_min_size(egui::Pos2::ZERO, vec2(1280.0, 800.0));
    let mut output = ctx.run_ui(
        egui::RawInput {
            screen_rect: Some(screen),
            time: Some(time),
            events,
            ..Default::default()
        },
        |ui| {
            if state.fullscreen {
                fullscreen(ui, state, None, None, actions);
            } else {
                show(ui, state, None, None, actions);
            }
        },
    );
    output.textures_delta.clear();
    output
}

/// Where the captions of the new Short and of the one leaving are: the
/// titles are looked for among everything drawn, clipped or not.
fn title_top(output: &egui::FullOutput, title: &str) -> Option<f32> {
    output.shapes.iter().find_map(|shape| match &shape.shape {
        egui::Shape::Text(text) if text.galley.text() == title => Some(text.pos.y),
        _ => None,
    })
}

#[test]
fn a_short_pushes_the_one_before_it_off_the_stage() {
    for back in [false, true] {
        let ctx = egui::Context::default();
        theme::install_fonts(&ctx);
        let mut state = State {
            view: ytnative_core::model::View::Watch,
            watching: Some(short("bbbbbbbbbbb", "New")),
            ..State::default()
        };
        let mut actions = Vec::new();
        for step in 0..3 {
            frame(&ctx, &mut state, f64::from(step), vec![], &mut actions);
        }
        let place = title_top(&frame(&ctx, &mut state, 9.0, vec![], &mut actions), "New")
            .expect("the Short is titled");

        state.short_slide = Some(ShortSlide::new(short("aaaaaaaaaaa", "Old"), back));
        frame(&ctx, &mut state, 10.0, vec![], &mut actions);
        let mut last = f32::INFINITY;
        let mut seen = 0;
        for step in 1..30 {
            let time = 10.0 + f64::from(step) * 0.01;
            let output = frame(&ctx, &mut state, time, vec![], &mut actions);
            let away = |title| {
                title_top(&output, title).map(|top| (top - place) * if back { -1.0 } else { 1.0 })
            };
            // A caption fully outside the stage is not drawn at all.
            if let Some(new) = away("New") {
                assert!(
                    new >= 0.0 && (new < last || new < 1.0),
                    "back={back}: {new} after {last}"
                );
                last = new;
                seen += 1;
            }
            if let Some(old) = away("Old") {
                assert!(
                    old < 0.0,
                    "back={back}: the old one goes the other way, not {old}"
                );
            }
        }
        assert!(
            seen >= 3,
            "back={back}: the new Short was drawn {seen} times on its way"
        );
        // Once the application forgets the slide, the Short is in its place.
        state.short_slide = None;
        let output = frame(&ctx, &mut state, 11.0, vec![], &mut actions);
        assert_eq!(title_top(&output, "New"), Some(place));
        assert_eq!(title_top(&output, "Old"), None);
        assert!(actions.is_empty());
    }
}

#[test]
fn nothing_is_drawn_outside_the_stage_while_shorts_slide() {
    for fullscreen in [false, true] {
        let ctx = egui::Context::default();
        theme::install_fonts(&ctx);
        let mut state = State {
            view: ytnative_core::model::View::Watch,
            watching: Some(short("bbbbbbbbbbb", "New")),
            fullscreen,
            ..State::default()
        };
        let mut actions = Vec::new();
        let output = frame(&ctx, &mut state, 1.0, vec![], &mut actions);
        let stage = output
            .shapes
            .iter()
            .filter_map(|shape| largest_black_rect(&shape.shape))
            .max_by(|a, b| a.area().total_cmp(&b.area()))
            .expect("the stage is black");
        state.short_slide = Some(ShortSlide::new(short("aaaaaaaaaaa", "Old"), false));
        frame(&ctx, &mut state, 2.0, vec![], &mut actions);
        let output = frame(&ctx, &mut state, 2.05, vec![], &mut actions);
        let moving: Vec<_> = output
            .shapes
            .iter()
            .filter(|shape| {
                largest_black_rect(&shape.shape)
                    .is_some_and(|rect| (rect.area() - stage.area()).abs() < 1.0 && rect != stage)
            })
            .collect();
        assert_eq!(
            moving.len(),
            2,
            "fullscreen={fullscreen}: both Shorts are drawn"
        );
        for shape in moving {
            assert!(
                stage.expand(0.5).contains_rect(shape.clip_rect),
                "fullscreen={fullscreen}: {:?} is clipped to {stage:?}",
                shape.clip_rect
            );
        }
    }
}

#[test]
fn a_slide_changes_no_id_of_the_page() {
    let ctx = egui::Context::default();
    theme::install_fonts(&ctx);
    ctx.options_mut(|options| options.warn_on_id_clash = true);
    let mut state = State {
        view: ytnative_core::model::View::Watch,
        watching: Some(short("bbbbbbbbbbb", "New")),
        ..State::default()
    };
    let mut actions = Vec::new();
    let video_id = |ctx: &egui::Context| {
        ctx.data(|data| data.get_temp::<egui::Id>(egui::Id::unique("video-keyboard-focus")))
    };
    frame(&ctx, &mut state, 1.0, vec![], &mut actions);
    let before = video_id(&ctx);
    assert!(before.is_some());
    state.short_slide = Some(ShortSlide::new(short("aaaaaaaaaaa", "Old"), false));
    for step in 0..4 {
        let output = frame(
            &ctx,
            &mut state,
            2.0 + f64::from(step) * 0.05,
            vec![],
            &mut actions,
        );
        assert_eq!(video_id(&ctx), before);
        assert!(!texts(&output).iter().any(|(text, _)| text.contains("ID")));
    }
}
