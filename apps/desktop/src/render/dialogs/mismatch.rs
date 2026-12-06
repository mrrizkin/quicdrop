use super::*;

use crate::app::AppView;
use crate::model::*;
use crate::render::{key_value, muted};
use crate::widgets::*;
use gpui::prelude::*;
use gpui::{div, px, AnyElement, FontWeight};

impl AppView {
    pub fn mismatch_card(&self, cx: &mut gpui::Context<Self>) -> AnyElement {
        let palette = self.palette;
        let Some(draft) = &self.mismatch else {
            return div().into_any_element();
        };
        let can_relink = draft.actual != "unknown";
        modal_card(&palette, 500.0)
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(10.0))
                    .px(px(16.0))
                    .py(px(13.0))
                    .child(icon("icons/alert.svg", 15.0, palette.err))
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
                                    .text_color(palette.err)
                                    .child("Identity mismatch"),
                            )
                            .child(muted(draft.addr.clone(), &palette)),
                    )
                    .child(
                        icon_button("mismatch-close", "icons/x.svg", 13.0, palette.text2, palette.sel)
                            .on_click(cx.listener(|this, _, _, cx| this.close_modal(cx))),
                    ),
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
                        div()
                            .text_size(px(11.5))
                            .text_color(palette.text)
                            .child(format!(
                                "{} presented a certificate for device {} instead of the pinned device {}.",
                                if draft.name.is_empty() {
                                    draft.addr.clone()
                                } else {
                                    format!("{} ({})", draft.name, draft.addr)
                                },
                                short_id(&draft.actual),
                                short_id(&draft.expected)
                            )),
                    )
                    .child(key_value("Address", draft.addr.clone(), &palette))
                    .child(key_value("Pinned id", short_id(&draft.expected), &palette))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_between()
                            .child(muted("Received id", &palette))
                            .child(
                                div()
                                    .text_size(px(11.0))
                                    .text_color(palette.err)
                                    .child(short_id(&draft.actual)),
                            ),
                    )
                    .child(muted(
                        "This could mean a different device is listening on this address, or the certificate was regenerated. Only re-link if you trust this change.",
                        &palette,
                    )),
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
                    .child(pill("mismatch-dismiss", "Dismiss", Pill::Outline, &palette).on_click(
                        cx.listener(|this, _, _, cx| this.close_modal(cx)),
                    ))
                    .child(
                        pill("mismatch-relink", "Re-link device", Pill::DangerOutline, &palette)
                            .when(!can_relink, |this| this.opacity(0.45))
                            .on_click(cx.listener(|this, _, _, cx| this.relink(cx))),
                    ),
            )
            .into_any_element()
    }
}
