use super::comments::comment_row;
use super::layout::SIDEBAR_WIDTH;
use super::menus::save_menu;
use super::*;
use ytnative_core::model::Span;

mod chapters;
mod comments;
mod layout;
mod page;
mod shorts;

fn row(id: &str, replies: u32) -> CommentRow {
    CommentRow {
        id: id.to_owned(),
        author: Some("@someone".to_owned()),
        author_id: Some("UCx".to_owned()),
        author_avatar: None,
        text: vec![Span::Text("a comment ".repeat(40))],
        image: None,
        published: "1 day ago".to_owned(),
        likes: Some(3),
        replies,
        replies_token: None,
        pinned: false,
        by_owner: false,
        hearted: true,
    }
}

/// Every piece of text drawn, and where.
fn texts(output: &egui::FullOutput) -> Vec<(String, Rect)> {
    fn collect(shape: &egui::Shape, clip: Rect, found: &mut Vec<(String, Rect)>) {
        match shape {
            egui::Shape::Text(text) => {
                let rect = Rect::from_min_size(text.pos, text.galley.size());
                if clip.intersects(rect) {
                    found.push((text.galley.text().to_owned(), rect));
                }
            }
            egui::Shape::Vec(shapes) => {
                for shape in shapes {
                    collect(shape, clip, found);
                }
            }
            _ => {}
        }
    }
    let mut found = Vec::new();
    for shape in &output.shapes {
        collect(&shape.shape, shape.clip_rect, &mut found);
    }
    found
}

fn text_at(output: &egui::FullOutput, wanted: &str) -> Option<Rect> {
    texts(output)
        .into_iter()
        .find_map(|(text, rect)| (text == wanted).then_some(rect))
}

fn largest_black_rect(shape: &egui::Shape) -> Option<Rect> {
    match shape {
        egui::Shape::Rect(rect) if rect.fill == Color32::BLACK => Some(rect.rect),
        egui::Shape::Vec(shapes) => shapes
            .iter()
            .filter_map(largest_black_rect)
            .max_by(|a, b| (a.width() * a.height()).total_cmp(&(b.width() * b.height()))),
        _ => None,
    }
}
