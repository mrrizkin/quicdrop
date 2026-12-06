//! Window chrome, sidebar, and the transfers list.

mod dialogs;
mod files;
mod pane;
mod peer_row;
mod sidebar;
mod transfers;
mod trusted;

use crate::app::{AppView, ToastTone};
use crate::theme::Palette;
use gpui::prelude::*;
use gpui::{div, px, AnyElement, Div, ExternalPaths, FontWeight, Hsla, MouseButton, SharedString};

impl AppView {
    pub(super) fn shell(
        &mut self,
        window: &mut gpui::Window,
        cx: &mut gpui::Context<Self>,
    ) -> gpui::Stateful<Div> {
        self.sync_filter(cx);
        self.pump_pending_inputs(window, cx);
        let palette = self.palette;
        div()
            .id("shell")
            .flex()
            .size_full()
            .bg(palette.bg)
            .text_color(palette.text)
            .child(self.sidebar(cx))
            .child(self.main(window, cx))
            .children(self.modal_overlay(window, cx))
            .children(self.toast_overlay())
            .on_drop(cx.listener(|this, paths: &ExternalPaths, _window, cx| {
                this.drop_paths(paths.paths().to_vec(), cx);
            }))
    }

    // ---------------------------------------------------------------- overlay bits
    pub(super) fn toast_overlay(&self) -> Option<Div> {
        let toast = self.toast.as_ref()?;
        let palette = self.palette;
        let (fg, bg) = match toast.tone {
            ToastTone::Info => (palette.text, palette.panel),
            ToastTone::Good => (palette.ok, palette.ok_bg),
            ToastTone::Bad => (palette.err, palette.err_bg),
        };
        Some(
            div()
                .absolute()
                .left(px(0.0))
                .right(px(0.0))
                .bottom(px(18.0))
                .flex()
                .justify_center()
                .child(
                    div()
                        .px(px(14.0))
                        .py(px(9.0))
                        .rounded(px(8.0))
                        .bg(bg)
                        .border_1()
                        .border_color(palette.sep)
                        .shadow_md()
                        .text_size(px(11.5))
                        .text_color(fg)
                        .child(toast.message.clone()),
                ),
        )
    }

    pub(super) fn modal_overlay(
        &mut self,
        window: &mut gpui::Window,
        cx: &mut gpui::Context<Self>,
    ) -> Option<AnyElement> {
        let modal = self.modal?;
        let card: AnyElement = match modal {
            crate::app::Modal::Approval => self.approval_card(cx).into_any_element(),
            crate::app::Modal::AddDevice => self.add_device_card(window, cx),
            crate::app::Modal::Settings(pane) => self.settings_card(pane, window, cx),
            crate::app::Modal::Link => self.link_card(window, cx),
            crate::app::Modal::Mismatch => self.mismatch_card(cx),
        };
        Some(
            div()
                .absolute()
                .top(px(0.0))
                .left(px(0.0))
                .size_full()
                .flex()
                .items_center()
                .justify_center()
                .bg(gpui::hsla(0.0, 0.0, 0.0, 0.35))
                .on_mouse_down(MouseButton::Left, |_, _, _| {})
                .child(card)
                .into_any_element(),
        )
    }
}

impl gpui::Render for AppView {
    fn render(
        &mut self,
        window: &mut gpui::Window,
        cx: &mut gpui::Context<Self>,
    ) -> impl gpui::IntoElement {
        self.shell(window, cx)
    }
}

pub(crate) fn muted(text: impl Into<SharedString>, palette: &Palette) -> Div {
    div()
        .text_size(px(11.0))
        .text_color(palette.text3)
        .child(text.into())
}

pub(crate) fn strong(text: impl Into<SharedString>, palette: &Palette) -> Div {
    div()
        .text_size(px(13.0))
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(palette.text)
        .child(text.into())
}

pub(crate) fn key_value(
    label: impl Into<String>,
    value: impl Into<SharedString>,
    palette: &Palette,
) -> Div {
    div()
        .flex()
        .items_center()
        .justify_between()
        .gap(px(12.0))
        .py(px(3.0))
        .child(muted(label.into(), palette))
        .child(
            div()
                .text_size(px(11.0))
                .text_color(palette.text)
                .child(value.into()),
        )
}

pub(crate) fn hsla_tint(color: Hsla, alpha: f32) -> Hsla {
    Hsla { a: alpha, ..color }
}
