use crate::app::AppView;
use crate::model::*;
use crate::widgets::*;
use gpui::prelude::*;
use gpui::{div, px, AnyElement, SharedString};

impl AppView {
    pub(super) fn trust_section(&self, cx: &mut gpui::Context<Self>) -> AnyElement {
        let palette = self.palette;
        let trust = if self.trust.is_empty() {
            div()
                .px(px(6.0))
                .py(px(4.0))
                .text_size(px(11.0))
                .text_color(palette.text3)
                .child("None yet")
                .into_any_element()
        } else {
            let mut column = div().flex().flex_col();
            for peer in self.trust.iter().take(6) {
                let device_id = peer.device_id.clone();
                column = column.child(
                    div()
                        .id(SharedString::from(format!("trust-{}", peer.device_id)))
                        .flex()
                        .items_center()
                        .gap(px(8.0))
                        .px(px(6.0))
                        .py(px(4.0))
                        .rounded(px(6.0))
                        .hover(|style| style.bg(palette.sel))
                        .child(avatar(&peer.name, &peer.device_id, 22.0, &palette))
                        .child(
                            div()
                                .flex()
                                .flex_col()
                                .flex_1()
                                .overflow_hidden()
                                .child(
                                    div()
                                        .text_size(px(11.5))
                                        .text_color(palette.text)
                                        .overflow_hidden()
                                        .child(peer.name.clone()),
                                )
                                .child(div().text_size(px(10.0)).text_color(palette.text3).child(
                                    format!(
                                        "{} · {}",
                                        short_id(&peer.device_id),
                                        time_ago(peer.last_seen)
                                    ),
                                )),
                        )
                        .child(
                            icon_button(
                                SharedString::from(format!("forget-{}", peer.device_id)),
                                "icons/trash.svg",
                                13.0,
                                palette.text3,
                                palette.sep2,
                            )
                            .on_click(cx.listener(
                                move |this, _, _, cx| {
                                    this.forget(device_id.clone(), cx);
                                },
                            )),
                        ),
                );
            }
            column.into_any_element()
        };
        trust
    }
}
