use super::*;

use crate::app::AppView;
use crate::render::muted;
use crate::widgets::*;
use gpui::prelude::*;
use gpui::{div, px, AnyElement, FontWeight};

impl AppView {
    // ---------------------------------------------------------------- add device
    pub fn add_device_card(
        &self,
        _window: &mut gpui::Window,
        cx: &mut gpui::Context<Self>,
    ) -> AnyElement {
        let palette = self.palette;
        let Some(draft) = &self.add else {
            return div().into_any_element();
        };
        let error = draft.error.clone();
        let hint = error.clone().unwrap_or_else(|| {
            "A MagicDNS or DNS name works when discovery cannot cross the network. The port is ignored when the address already includes one.".into()
        });
        let hint_color = if error.is_some() {
            palette.err
        } else {
            palette.text3
        };
        let address = draft.address.clone();
        address.update(cx, |_, cx| cx.notify());

        let close = icon_button("add-close", "icons/x.svg", 13.0, palette.text2, palette.sel)
            .on_click(cx.listener(|this, _, _, cx| {
                this.add = None;
                this.modal = None;
                cx.notify();
            }));

        modal_card(&palette, 440.0)
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(10.0))
                    .px(px(16.0))
                    .py(px(13.0))
                    .child(icon("icons/plus.svg", 15.0, palette.text2))
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .flex_1()
                            .child(
                                div()
                                    .text_size(px(13.0))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .child("Add device"),
                            )
                            .child(muted("Reach a device by hostname or IP.", &palette)),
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
                    .child(
                        field("Address", &palette)
                            .child(gpui_component::input::Input::new(&draft.address)),
                    )
                    .child(
                        field("Port", &palette)
                            .child(gpui_component::input::Input::new(&draft.port)),
                    )
                    .child(
                        field("Label", &palette)
                            .child(gpui_component::input::Input::new(&draft.label)),
                    )
                    .child(div().text_size(px(10.5)).text_color(hint_color).child(hint)),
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
                    .child(
                        pill("add-cancel", "Cancel", Pill::Outline, &palette).on_click(
                            cx.listener(|this, _, _, cx| {
                                this.add = None;
                                this.modal = None;
                                cx.notify();
                            }),
                        ),
                    )
                    .child(
                        pill("add-submit", "Add device", Pill::Primary, &palette).on_click(
                            cx.listener(|this, _, window, cx| this.submit_add_device(window, cx)),
                        ),
                    ),
            )
            .into_any_element()
    }
}
