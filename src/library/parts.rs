//! The small shapes the library is built from: covers, buttons, the note count, washed matches.
use super::index::SearchHit;
use crate::ui::{Skin, hsl};
use gpui::{
    Div, FontWeight, HighlightStyle, ObjectFit, Stateful, StyledText, div, img, prelude::*, px, rgb,
};

#[derive(Clone, Copy, PartialEq)]
pub enum Kind {
    /// The one main action of a place, in the print colour.
    Solid,
    /// An action that makes something of the reader's, in their ink.
    Ink,
    Ghost,
}

pub fn key(text: &'static str, skin: &Skin) -> Div {
    div()
        .flex_none()
        .px(px(5.))
        .rounded(skin.r_control)
        .border_1()
        .border_color(rgb(skin.c.rule))
        .text_size(skin.label(11.5))
        .line_height(px(17.))
        .text_color(rgb(skin.c.faint))
        .child(text)
}

pub fn button(id: &'static str, label: &'static str, kind: Kind, skin: &Skin) -> Stateful<Div> {
    let base = div()
        .id(id)
        .h(px(32.))
        .px(px(14.))
        .flex()
        .flex_none()
        .items_center()
        .rounded(skin.r_control)
        .cursor_pointer()
        .text_size(skin.label(14.))
        .font_weight(FontWeight::MEDIUM)
        .hover(|s| s.opacity(0.88))
        .child(label);
    match kind {
        Kind::Solid => base.bg(rgb(skin.c.print)).text_color(rgb(skin.c.paper)),
        Kind::Ink => {
            base.bg(rgb(skin.c.ink))
                .text_color(rgb(if skin.dark { 0x101114 } else { 0xffffff }))
        }
        Kind::Ghost => base.border_1().border_color(rgb(skin.c.rule)),
    }
}

/// A cover: the book's own when it has one, otherwise its title set on paper. Never a grey box.
fn cover(hit: &SearchHit, w: f32, h: f32, skin: &Skin) -> Div {
    let frame = div()
        .w(px(w))
        .h(px(h))
        .flex_none()
        .rounded(skin.r_cover)
        .overflow_hidden()
        .shadow(skin.cover_shadow());
    if let Some(path) = &hit.cover {
        return frame.child(
            img(path.clone())
                .size_full()
                .object_fit(ObjectFit::Cover)
                .rounded(skin.r_cover),
        );
    }
    let title = (w / 7.5).clamp(5., 15.);
    let pad = (w / 9.).clamp(3., 12.);
    frame
        .bg(rgb(skin.c.desk))
        .border_1()
        .border_color(rgb(skin.c.rule))
        .p(px(pad))
        .flex()
        .flex_col()
        .justify_between()
        .child(
            div()
                .overflow_hidden()
                .max_h(px(h * 0.62))
                .font_family(skin.read.clone())
                .font_weight(skin.title_weight)
                .text_size(px(title))
                .line_height(px(title * 1.22))
                .text_color(rgb(skin.c.print))
                .child(hit.title.clone()),
        )
        .child(
            div()
                .flex()
                .flex_col()
                .gap(px(pad / 2.))
                .child(div().w(px(w / 4.)).h(px(1.)).bg(rgb(skin.c.print)))
                .when(w >= 80. && !hit.author.is_empty(), |d| {
                    d.child(
                        div()
                            .truncate()
                            .text_size(px((title * 0.72).max(9.)))
                            .text_color(rgb(skin.c.quiet))
                            .child(hit.author.clone()),
                    )
                }),
        )
}
pub fn small_cover(hit: &SearchHit, skin: &Skin) -> Div {
    cover(hit, 36., 52., skin)
}
pub fn big_cover(hit: &SearchHit, skin: &Skin) -> Div {
    cover(hit, 112., 164., skin)
}
pub fn wall_cover(hit: &SearchHit, cell: f32, selected: bool, skin: &Skin) -> Div {
    let inner = cover(hit, cell, (cell * 1.5).floor(), skin);
    if selected {
        inner.border_2().border_color(rgb(skin.c.ink))
    } else {
        inner
    }
}

/// The reader's mark on a row: a tick in their colour and how many notes.
pub fn note_count(n: usize, skin: &Skin) -> Div {
    if n == 0 {
        return div();
    }
    div()
        .flex()
        .items_center()
        .gap(px(6.))
        .text_size(skin.label(12.5))
        .text_color(rgb(skin.c.ink))
        .child(div().w(px(2.)).h(px(12.)).bg(rgb(skin.c.tick)))
        .child(if n == 1 {
            "1 note".to_owned()
        } else {
            format!("{} notes", crate::ui::count(n))
        })
}

/// Where the words asked for sit in `text`. The index marks its own matches with
/// control characters; anything else is matched word by word.
fn matches(text: &str, query: &str) -> (String, Vec<std::ops::Range<usize>>) {
    if text.contains('\u{2}') {
        let (mut clean, mut found, mut open) = (String::new(), Vec::new(), None);
        for c in text.chars() {
            match c {
                '\u{2}' => open = Some(clean.len()),
                '\u{3}' => {
                    if let Some(start) = open.take() {
                        found.push(start..clean.len());
                    }
                }
                c => clean.push(c),
            }
        }
        return (clean, found);
    }
    let words: Vec<String> = query
        .split(|c: char| !c.is_alphanumeric())
        .filter(|w| w.chars().count() >= 2)
        .map(regex::escape)
        .collect();
    let mut found = Vec::new();
    if !words.is_empty()
        && let Ok(any) = regex::Regex::new(&format!("(?i){}", words.join("|")))
    {
        found.extend(any.find_iter(text).map(|m| m.range()));
    }
    (text.to_owned(), found)
}
pub fn marked(text: &str, query: &str, skin: &Skin) -> StyledText {
    let (clean, found) = matches(text, query);
    let wash = HighlightStyle {
        background_color: Some(hsl(skin.c.wash)),
        color: Some(hsl(skin.c.print)),
        ..Default::default()
    };
    StyledText::new(clean).with_highlights(found.into_iter().map(|range| (range, wash)))
}

/// Shown over the library while something is dragged in.
pub fn drop_zone(inbox: String, skin: &Skin) -> Div {
    div()
        .absolute()
        .inset(px(8.))
        .rounded(skin.r_pop)
        .border_2()
        .border_color(rgb(skin.c.ink))
        .bg(hsl(skin.c.ink).opacity(0.05))
        .flex()
        .justify_center()
        .items_end()
        .pb(px(36.))
        .child(
            div()
                .px(px(18.))
                .py(px(8.))
                .rounded(skin.r_control)
                .bg(rgb(skin.c.ink))
                .text_color(rgb(if skin.dark { 0x101114 } else { 0xffffff }))
                .text_size(skin.label(14.5))
                .font_weight(FontWeight::MEDIUM)
                .child(format!("Drop to add to Inbox · {inbox}")),
        )
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn matches_come_from_the_index_marks_or_from_the_words() {
        let (clean, found) = matches("the \u{2}commons\u{3} is a …", "commons");
        assert_eq!(clean, "the commons is a …");
        assert_eq!(&clean[found[0].clone()], "commons");
        let (clean, found) = matches("Café society and the Commons", "commons café");
        assert_eq!(found.len(), 2);
        assert_eq!(&clean[found[0].clone()], "Café");
        assert_eq!(&clean[found[1].clone()], "Commons");
    }
}
