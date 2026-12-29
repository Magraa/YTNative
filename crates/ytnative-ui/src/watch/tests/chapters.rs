use super::*;
use ytnative_core::model::{Chapter, Details};

fn state(chapters: usize) -> State {
    State {
        view: ytnative_core::model::View::Watch,
        watching: Some(Video::from_id("aaaaaaaaaaa".to_owned())),
        up_next: vec![Video::from_id("bbbbbbbbbbb".to_owned())],
        details: Fetch::Ready(Details {
            id: "aaaaaaaaaaa".to_owned(),
            chapters: (0..chapters)
                .map(|index| Chapter {
                    name: format!("Part {index}"),
                    seconds: index as u32 * 60,
                })
                .collect(),
            ..Details::default()
        }),
        ..State::default()
    }
}

fn frame(
    ctx: &egui::Context,
    state: &mut State,
    width: f32,
    position: f64,
    events: Vec<egui::Event>,
    actions: &mut Vec<Action>,
) -> egui::FullOutput {
    let status = Status {
        position,
        duration: 36_000.0,
        paused: true,
        video_aspect: 16.0 / 9.0,
        ..Status::default()
    };
    let mut output = ctx.run_ui(
        egui::RawInput {
            screen_rect: Some(Rect::from_min_size(pos2(0.0, 0.0), vec2(width, 800.0))),
            events,
            ..Default::default()
        },
        |ui| show(ui, state, Some(&status), None, actions),
    );
    output.textures_delta.clear();
    output
}

fn video_rect(output: &egui::FullOutput) -> Rect {
    output
        .shapes
        .iter()
        .filter_map(|shape| largest_black_rect(&shape.shape))
        .max_by(|a, b| a.area().total_cmp(&b.area()))
        .expect("the video pane is black")
}

#[test]
fn chapters_sit_right_of_the_video_with_up_next_below_them() {
    // Many chapters scroll in their own list: Up next still starts beside
    // the video.
    for chapters in [3, 200] {
        let ctx = egui::Context::default();
        theme::install_fonts(&ctx);
        let mut state = state(chapters);
        let mut output = None;
        for _ in 0..3 {
            output = Some(frame(
                &ctx,
                &mut state,
                1280.0,
                0.0,
                vec![],
                &mut Vec::new(),
            ));
        }
        let output = output.unwrap();
        let video = video_rect(&output);
        let heading = text_at(&output, "Chapters").expect("the chapters are listed");
        let up_next = text_at(&output, "Up next").expect("Up next is listed");
        assert!(
            heading.left() > video.right(),
            "{heading:?} beside {video:?}"
        );
        assert!((heading.top() - video.top()).abs() < 12.0);
        assert!(up_next.left() > video.right());
        assert!(up_next.top() > heading.bottom());
        assert!(
            up_next.bottom() < video.bottom(),
            "{chapters} chapters pushed Up next to {up_next:?}, below {video:?}"
        );
    }
}

#[test]
fn chapters_stay_under_the_video_in_theater_and_in_a_narrow_window() {
    for (width, theater) in [(1280.0, true), (700.0, false)] {
        let ctx = egui::Context::default();
        theme::install_fonts(&ctx);
        let mut state = state(3);
        state.settings.theater = theater;
        let mut actions = Vec::new();
        // They can start below the fold.
        let wheel = vec![
            egui::Event::PointerMoved(pos2(300.0, 300.0)),
            egui::Event::MouseWheel {
                unit: egui::MouseWheelUnit::Point,
                phase: egui::TouchPhase::Move,
                source: egui::MouseWheelSource::Unknown,
                delta: vec2(0.0, -120.0),
                modifiers: egui::Modifiers::NONE,
            },
        ];
        let heading = (0..20)
            .find_map(|_| {
                let output = frame(&ctx, &mut state, width, 0.0, wheel.clone(), &mut actions);
                text_at(&output, "Chapters")
            })
            .expect("the chapters are listed");
        assert!(
            heading.left() < 40.0,
            "in the column of the video at width={width}, theater={theater}, not {heading:?}"
        );
    }
}

#[test]
fn the_list_beside_the_video_follows_it_and_a_click_seeks() {
    let ctx = egui::Context::default();
    theme::install_fonts(&ctx);
    let mut state = state(200);
    let mut actions = Vec::new();
    for _ in 0..3 {
        let output = frame(&ctx, &mut state, 1280.0, 0.0, vec![], &mut actions);
        assert!(texts(&output).iter().any(|(text, _)| text == "0:00Part 0"));
    }
    // Far into the video, its chapter comes into view by itself.
    let mut row = None;
    for _ in 0..60 {
        let output = frame(
            &ctx,
            &mut state,
            1280.0,
            150.0 * 60.0 + 5.0,
            vec![],
            &mut actions,
        );
        row = texts(&output)
            .into_iter()
            .find_map(|(text, rect)| (text == "2:30:00Part 150").then_some(rect));
    }
    let row = row.expect("the current chapter is in view").center();
    // With the pointer on the list, a later chapter does not move it.
    for _ in 0..30 {
        let events = vec![egui::Event::PointerMoved(row)];
        let output = frame(&ctx, &mut state, 1280.0, 190.0 * 60.0, events, &mut actions);
        assert!(
            texts(&output)
                .iter()
                .any(|(text, rect)| text == "2:30:00Part 150" && rect.contains(row))
        );
    }
    for pressed in [true, false] {
        let events = vec![egui::Event::PointerButton {
            pos: row,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        }];
        frame(&ctx, &mut state, 1280.0, 190.0 * 60.0, events, &mut actions);
    }
    assert_eq!(
        actions,
        [Action::SeekTo {
            seconds: 9_000.0,
            exact: true
        }]
    );
}

#[test]
fn a_long_chapter_name_is_cut_and_not_drawn_past_its_column() {
    let ctx = egui::Context::default();
    theme::install_fonts(&ctx);
    let mut state = state(1);
    if let Fetch::Ready(details) = &mut state.details {
        details.chapters[0].name = "Harness engineering explained ".repeat(20);
    }
    let mut output = frame(&ctx, &mut state, 1280.0, 0.0, vec![], &mut Vec::new());
    for _ in 0..2 {
        output = frame(&ctx, &mut state, 1280.0, 0.0, vec![], &mut Vec::new());
    }
    let (_, rect) = texts(&output)
        .into_iter()
        .find(|(text, _)| text.contains("Harness engineering"))
        .expect("the chapter is listed");
    assert!(
        rect.right() <= 1280.0 - 16.0,
        "cut at the column, not {rect:?}"
    );
    assert!(rect.height() < 30.0, "on one line, not {rect:?}");
}
