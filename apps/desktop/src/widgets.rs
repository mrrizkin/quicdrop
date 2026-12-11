//! Small building blocks shared by the window and its dialogs.

use crate::theme::Palette;
use gpui::prelude::*;
use gpui::{div, px, Div, FontWeight, Hsla, SharedString, Stateful};
use gpui_component::Icon;

pub fn icon(path: &str, size: f32, tint: Hsla) -> Icon {
    Icon::default()
        .path(SharedString::from(path.to_string()))
        .text_color(tint)
        .size(px(size))
}

pub fn icon_button(
    id: impl Into<SharedString>,
    path: &str,
    size: f32,
    tint: Hsla,
    hover: Hsla,
) -> Stateful<Div> {
    div()
        .id(id.into())
        .flex()
        .items_center()
        .justify_center()
        .size(px(size + 14.0))
        .rounded(px(6.0))
        .cursor_pointer()
        .hover(move |style| style.bg(hover))
        .child(icon(path, size, tint))
}

pub fn avatar(name: &str, seed: &str, size: f32, palette: &Palette) -> Div {
    div()
        .flex()
        .items_center()
        .justify_center()
        .flex_shrink_0()
        .size(px(size))
        .rounded_full()
        .bg(palette.avatar(seed))
        .text_color(palette.avatar_text(seed))
        .text_size(px(size * 0.42))
        .font_weight(FontWeight::SEMIBOLD)
        .child(crate::model::initial(name))
}

pub fn dot(color: Hsla, size: f32) -> Div {
    div()
        .flex_shrink_0()
        .size(px(size))
        .rounded_full()
        .bg(color)
}

pub fn chip(text: impl Into<SharedString>, fg: Hsla, bg: Hsla) -> Div {
    div()
        .flex()
        .items_center()
        .h(px(18.0))
        .px(px(6.0))
        .rounded(px(5.0))
        .bg(bg)
        .text_color(fg)
        .text_size(px(10.5))
        .font_weight(FontWeight::SEMIBOLD)
        .child(text.into())
}

pub fn tiny_label(text: impl Into<SharedString>, color: Hsla) -> Div {
    div()
        .text_size(px(10.5))
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(color)
        .child(text.into())
}

pub fn divider(color: Hsla) -> Div {
    div().h(px(1.0)).w_full().bg(color)
}

/// A progress track with a filled portion; `ratio` is clamped to 0..=1.
pub fn progress(ratio: f32, fill: Hsla, track: Hsla, height: f32) -> Div {
    let ratio = ratio.clamp(0.0, 1.0);
    div()
        .w_full()
        .h(px(height))
        .rounded_full()
        .bg(track)
        .overflow_hidden()
        .child(
            div()
                .h_full()
                .w(gpui::relative(ratio))
                .rounded_full()
                .bg(fill),
        )
}

/// Section caption used in the sidebar ("Devices", "Trusted").
pub fn caption(text: impl Into<SharedString>, palette: &Palette) -> Div {
    div()
        .flex()
        .items_center()
        .gap(px(6.0))
        .text_size(px(10.5))
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(palette.text3)
        .child(text.into())
}

pub fn field(label: impl Into<SharedString>, palette: &Palette) -> Div {
    div().flex().flex_col().gap(px(5.0)).child(
        div()
            .text_size(px(11.5))
            .text_color(palette.text2)
            .child(label.into()),
    )
}
