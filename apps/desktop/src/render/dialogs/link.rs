use super::*;

use crate::app::AppView;
use crate::model::*;
use crate::render::muted;
use crate::widgets::*;
use gpui::prelude::*;
use gpui::{div, px, AnyElement, FontWeight};

impl AppView {
    // ---------------------------------------------------------------- linking
    pub fn link_card(
        &self,
        _window: &mut gpui::Window,
        cx: &mut gpui::Context<Self>,
    ) -> AnyElement {
        let palette = self.palette;
        let Some(draft) = &self.link else {
            return div().into_any_element();
        };
        let close = icon_button(
            "link-close",
            "icons/x.svg",
            13.0,
            palette.text2,
            palette.sel,
        )
        .on_click(cx.listener(|this, _, _, cx| this.decline_link(cx)));
        let label_input = draft.label.clone();

        modal_card(&palette, 470.0)
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(10.0))
                    .px(px(16.0))
                    .py(px(13.0))
                    .child(icon("icons/link.svg", 15.0, palette.text2))
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .flex_1()
                            .overflow_hidden()
                            .child(
                                div()
                                    .text_size(px(13.0))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .child("Link device identity"),
                            )
                            .child(muted(draft.addr.clone(), &palette)),
                    )
                    .child(close),
            )
            .child(divider(palette.sep2))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(10.0))
                    .px(px(16.0))
                    .py(px(14.0))
                    .child(muted(
                        "Pin this device's verified certificate fingerprint for future transfers to this address.",
                        &palette,
                    ))
                    .child(
                        field("Device fingerprint", &palette).child(
                            div()
                                .flex()
                                .items_center()
                                .h(px(28.0))
                                .px(px(8.0))
                                .rounded(px(6.0))
                                .bg(palette.side)
                                .border_1()
                                .border_color(palette.sep2)
                                .text_size(px(11.5))
                                .text_color(palette.text)
                                .child(format!("{} · {}", short_id(&draft.device_id), draft.name)),
                        ),
                    )
                    .child(
                        field("Platform", &palette).child(
                            div()
                                .flex()
                                .items_center()
                                .h(px(28.0))
                                .px(px(8.0))
                                .rounded(px(6.0))
                                .bg(palette.side)
                                .border_1()
                                .border_color(palette.sep2)
                                .text_size(px(11.5))
                                .text_color(palette.text)
                                .child(if draft.platform.is_empty() {
                                    "unknown".to_string()
                                } else {
                                    draft.platform.clone()
                                }),
                        ),
                    )
                    .child(field("Display label", &palette).child(gpui_component::input::Input::new(&label_input))),
            )
            .child(divider(palette.sep2))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.0))
                    .px(px(16.0))
                    .py(px(12.0))
                    .child(div().flex_1())
                    .child(pill("link-decline", "Not now", Pill::Outline, &palette).on_click(
                        cx.listener(|this, _, _, cx| this.decline_link(cx)),
                    ))
                    .child(pill("link-confirm", "Link device", Pill::Primary, &palette).on_click(
                        cx.listener(move |this, _, _, cx| {
                            let label = label_input.read(cx).value().trim().to_string();
                            this.confirm_link(label, cx);
                        }),
                    )),
            )
            .into_any_element()
    }
}
