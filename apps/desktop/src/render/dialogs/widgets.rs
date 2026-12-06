use crate::render::hsla_tint;
use crate::theme::Palette;
use crate::widgets::*;
use gpui::prelude::*;
use gpui::{div, px, Div, FontWeight, SharedString, Stateful};

// ---------------------------------------------------------------- local widgets

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Pill {
    Primary,
    Outline,
    DangerGhost,
    DangerOutline,
}

pub fn pill(
    id: impl Into<SharedString>,
    label: &str,
    kind: Pill,
    palette: &Palette,
) -> Stateful<Div> {
    let (fg, bg, border) = match kind {
        Pill::Primary => (palette.accent_ink, palette.accent, palette.accent),
        Pill::Outline => (palette.text, palette.panel, palette.sep),
        Pill::DangerGhost => (palette.err, palette.err_bg, palette.err_bg),
        Pill::DangerOutline => (palette.err, palette.panel, palette.err),
    };
    let hover = match kind {
        Pill::Primary => palette.accent2,
        Pill::Outline => palette.side,
        Pill::DangerGhost => hsla_tint(palette.err_bg, 0.7),
        Pill::DangerOutline => palette.err_bg,
    };
    div()
        .id(id.into())
        .flex()
        .items_center()
        .justify_center()
        .h(px(28.0))
        .px(px(11.0))
        .rounded(px(6.0))
        .bg(bg)
        .border_1()
        .border_color(border)
        .text_size(px(11.5))
        .font_weight(FontWeight::MEDIUM)
        .text_color(fg)
        .cursor_pointer()
        .hover(move |style| style.bg(hover))
        .child(label.to_string())
}

pub(crate) fn choice_chip(
    id: impl Into<SharedString>,
    label: impl Into<SharedString>,
    selected: bool,
    palette: &Palette,
) -> Stateful<Div> {
    div()
        .id(id.into())
        .flex()
        .items_center()
        .justify_center()
        .h(px(26.0))
        .px(px(9.0))
        .rounded(px(6.0))
        .border_1()
        .border_color(if selected {
            palette.accent
        } else {
            palette.sep
        })
        .bg(if selected { palette.sel } else { palette.panel })
        .text_size(px(11.0))
        .text_color(if selected {
            palette.text
        } else {
            palette.text2
        })
        .cursor_pointer()
        .hover(|style| style.bg(palette.side))
        .child(label.into())
}

pub(crate) fn toggle_row(
    id: impl Into<SharedString>,
    title: &str,
    detail: &str,
    checked: bool,
    palette: &Palette,
) -> Stateful<Div> {
    div()
        .id(id.into())
        .flex()
        .items_center()
        .gap(px(9.0))
        .py(px(4.0))
        .cursor_pointer()
        .child(
            div()
                .flex()
                .items_center()
                .justify_center()
                .size(px(15.0))
                .rounded(px(4.0))
                .border_1()
                .border_color(if checked { palette.accent } else { palette.sep })
                .bg(if checked {
                    palette.accent
                } else {
                    palette.panel
                })
                .children(checked.then(|| icon("icons/check.svg", 10.0, palette.accent_ink))),
        )
        .child(
            div()
                .flex()
                .flex_col()
                .child(
                    div()
                        .text_size(px(11.5))
                        .text_color(palette.text)
                        .child(title.to_string()),
                )
                .child(
                    div()
                        .text_size(px(10.5))
                        .text_color(palette.text3)
                        .child(detail.to_string()),
                ),
        )
}

pub(crate) fn toggles(palette: &Palette) -> Div {
    div()
        .flex()
        .flex_col()
        .gap(px(2.0))
        .p(px(8.0))
        .rounded(px(8.0))
        .bg(palette.side)
}

pub(crate) fn modal_card(palette: &Palette, width: f32) -> Div {
    div()
        .flex()
        .flex_col()
        .w(px(width))
        .max_h(px(620.0))
        .rounded(px(12.0))
        .bg(palette.panel)
        .border_1()
        .border_color(palette.sep)
        .shadow_lg()
        .overflow_hidden()
}
