use super::*;

use crate::app::{AppView, Modal, Pane};
use crate::widgets::*;
use gpui::prelude::*;
use gpui::{div, px, AnyElement, FontWeight, SharedString};

mod about;
mod files;
mod general;
mod network;

impl AppView {
    // ---------------------------------------------------------------- settings
    pub fn settings_card(
        &self,
        pane: Pane,
        _window: &mut gpui::Window,
        cx: &mut gpui::Context<Self>,
    ) -> AnyElement {
        let palette = self.palette;
        let Some(draft) = &self.settings else {
            return div().into_any_element();
        };

        let mut nav = div()
            .flex()
            .flex_col()
            .gap(px(2.0))
            .w(px(150.0))
            .flex_shrink_0();
        for item in Pane::ALL {
            let active = item == pane;
            nav = nav.child(
                div()
                    .id(SharedString::from(format!("pane-{}", item.label())))
                    .flex()
                    .items_center()
                    .gap(px(8.0))
                    .h(px(30.0))
                    .px(px(8.0))
                    .rounded(px(6.0))
                    .cursor_pointer()
                    .when(active, |this| this.bg(palette.sel))
                    .hover(|style| style.bg(palette.sel))
                    .text_size(px(11.5))
                    .text_color(if active { palette.text } else { palette.text2 })
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.modal = Some(Modal::Settings(item));
                        if let Some(draft) = &mut this.settings {
                            draft.pane = item;
                        }
                        cx.notify();
                    }))
                    .child(icon(
                        item.icon(),
                        13.0,
                        if active {
                            palette.accent
                        } else {
                            palette.text3
                        },
                    ))
                    .child(item.label()),
            );
        }

        let body = match pane {
            Pane::General => self.settings_general(draft, cx),
            Pane::Files => self.settings_files(draft, cx),
            Pane::Network => self.settings_network(draft, cx),
            Pane::About => self.settings_about(cx),
        };

        let hint = draft.error.clone().unwrap_or_default();
        let hint_color = if draft.error.is_some() {
            palette.err
        } else {
            palette.text3
        };

        modal_card(&palette, 680.0)
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(10.0))
                    .px(px(16.0))
                    .py(px(13.0))
                    .child(icon("icons/sliders.svg", 15.0, palette.text2))
                    .child(
                        div()
                            .flex_1()
                            .text_size(px(13.0))
                            .font_weight(FontWeight::SEMIBOLD)
                            .child("Settings"),
                    )
                    .child(
                        icon_button(
                            "settings-close",
                            "icons/x.svg",
                            13.0,
                            palette.text2,
                            palette.sel,
                        )
                        .on_click(cx.listener(|this, _, _, cx| this.close_modal(cx))),
                    ),
            )
            .child(divider(palette.sep2))
            .child(
                div()
                    .flex()
                    .items_start()
                    .gap(px(12.0))
                    .px(px(12.0))
                    .py(px(12.0))
                    .h(px(408.0))
                    .child(nav)
                    .child(
                        div()
                            .id("settings-pane")
                            .flex()
                            .flex_col()
                            .flex_1()
                            .h_full()
                            .overflow_y_scroll()
                            .pr(px(6.0))
                            .child(body),
                    ),
            )
            .child(divider(palette.sep2))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.0))
                    .px(px(16.0))
                    .py(px(12.0))
                    .child(
                        div()
                            .flex_1()
                            .text_size(px(10.5))
                            .text_color(hint_color)
                            .child(hint),
                    )
                    .child(
                        pill("settings-close-2", "Close", Pill::Outline, &palette)
                            .on_click(cx.listener(|this, _, _, cx| this.close_modal(cx))),
                    )
                    .child(
                        pill("settings-save", "Save", Pill::Primary, &palette).on_click(
                            cx.listener(|this, _, window, cx| this.save_settings(window, cx)),
                        ),
                    ),
            )
            .into_any_element()
    }
}
