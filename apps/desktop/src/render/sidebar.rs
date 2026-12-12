use crate::app::AppView;
use crate::widgets::*;
use gpui::prelude::*;
use gpui::{div, px, Div, FontWeight};

const SIDEBAR_W: f32 = 268.0;

impl AppView {
    // ---------------------------------------------------------------- sidebar
    pub(super) fn sidebar(&self, cx: &mut gpui::Context<Self>) -> Div {
        let palette = self.palette;
        let mut list = div()
            .id("peer-scroll")
            .flex()
            .flex_col()
            .flex_1()
            .overflow_y_scroll()
            .px(px(8.0));

        if self.sections.count() == 0 {
            list = list.child(
                div()
                    .flex()
                    .flex_col()
                    .items_center()
                    .gap(px(8.0))
                    .py(px(26.0))
                    .child(icon("icons/inbox.svg", 22.0, palette.text3))
                    .child(
                        div()
                            .text_size(px(11.5))
                            .text_color(palette.text3)
                            .child("No devices nearby."),
                    )
                    .child(
                        div()
                            .text_size(px(10.5))
                            .text_color(palette.text3)
                            .child("Add one by address to reach it directly."),
                    ),
            );
        }

        for (title, rows) in [
            ("LAN", &self.sections.lan),
            ("Mesh", &self.sections.mesh),
            ("Saved addresses", &self.sections.saved),
        ] {
            if rows.is_empty() {
                continue;
            }
            list = list.child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .px(px(6.0))
                    .pt(px(10.0))
                    .pb(px(4.0))
                    .child(caption(title, &palette))
                    .child(
                        div()
                            .text_size(px(10.5))
                            .text_color(palette.text3)
                            .child(rows.len().to_string()),
                    ),
            );
            for row in rows {
                list = list.child(self.peer_row(row, cx));
            }
        }

        let trust = self.trust_section(cx);

        div()
            .flex()
            .flex_col()
            .flex_shrink_0()
            .w(px(SIDEBAR_W))
            .h_full()
            .bg(palette.side)
            .border_r_1()
            .border_color(palette.sep2)
            .child(
                // brand
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.0))
                    .px(px(12.0))
                    .pt(px(12.0))
                    .pb(px(8.0))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_center()
                            .size(px(22.0))
                            .rounded(px(6.0))
                            .bg(palette.accent)
                            .text_color(palette.accent_ink)
                            .child(crate::widgets::icon(
                                "icons/mark.svg",
                                15.0,
                                palette.accent_ink,
                            )),
                    )
                    .child(
                        div()
                            .flex_1()
                            .text_size(px(13.5))
                            .font_weight(FontWeight::SEMIBOLD)
                            .child("QuicDrop"),
                    )
                    .child(
                        icon_button(
                            "toggle-theme",
                            match self.palette.is_dark {
                                true => "icons/sun.svg",
                                false => "icons/moon.svg",
                            },
                            14.0,
                            palette.text2,
                            palette.sel,
                        )
                        .on_click(cx.listener(|this, _, window, cx| this.toggle_theme(window, cx))),
                    ),
            )
            .child(
                // this device
                div()
                    .flex()
                    .items_center()
                    .gap(px(9.0))
                    .mx(px(10.0))
                    .mb(px(6.0))
                    .p(px(8.0))
                    .rounded(px(8.0))
                    .bg(palette.panel)
                    .border_1()
                    .border_color(palette.sep2)
                    .child(avatar(
                        &self.status.name,
                        &self.status.device_id,
                        30.0,
                        &palette,
                    ))
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .flex_1()
                            .overflow_hidden()
                            .child(
                                div()
                                    .text_size(px(12.5))
                                    .font_weight(FontWeight::MEDIUM)
                                    .overflow_hidden()
                                    .child(if self.status.name.is_empty() {
                                        "starting".to_string()
                                    } else {
                                        self.status.name.clone()
                                    }),
                            )
                            .child(div().text_size(px(10.5)).text_color(palette.text3).child(
                                if self.status.short_id.is_empty() {
                                    "connecting…".to_string()
                                } else {
                                    format!("id {}", self.status.short_id)
                                },
                            )),
                    )
                    .child(dot(
                        if self.daemon_error.is_some() {
                            palette.err
                        } else {
                            palette.ok
                        },
                        6.0,
                    )),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .pl(px(14.0))
                    .pr(px(10.0))
                    .pb(px(2.0))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(6.0))
                            .child(caption("Devices", &palette))
                            .child(chip(
                                self.sections.count().to_string(),
                                palette.text2,
                                palette.sep2,
                            )),
                    )
                    .child(
                        icon_button(
                            "add-device",
                            "icons/plus.svg",
                            13.0,
                            palette.text2,
                            palette.sel,
                        )
                        .on_click(
                            cx.listener(|this, _, window, cx| this.open_add_device(window, cx)),
                        ),
                    ),
            )
            .child(list)
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(6.0))
                    .px(px(14.0))
                    .pt(px(10.0))
                    .pb(px(4.0))
                    .child(caption("Trusted", &palette))
                    .child(chip(
                        self.trust.len().to_string(),
                        palette.text2,
                        palette.sep2,
                    )),
            )
            .child(div().px(px(8.0)).child(trust))
            .child(div().flex_1())
            .child(divider(palette.sep2))
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .px(px(10.0))
                    .py(px(6.0))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(6.0))
                            .child(
                                icon_button(
                                    "settings",
                                    "icons/sliders.svg",
                                    14.0,
                                    palette.text2,
                                    palette.sel,
                                )
                                .on_click(
                                    cx.listener(|this, _, window, cx| {
                                        this.open_settings(window, cx)
                                    }),
                                ),
                            )
                            .child(div().text_size(px(10.5)).text_color(palette.text3).child(
                                if self.status.quic_port == 0 {
                                    format!("v{}", self.status.version)
                                } else {
                                    format!(
                                        "v{} · udp/{}",
                                        self.status.version, self.status.quic_port
                                    )
                                },
                            )),
                    )
                    .child(
                        icon_button(
                            "open-out",
                            "icons/folder.svg",
                            14.0,
                            palette.text2,
                            palette.sel,
                        )
                        .on_click(cx.listener(|this, _, _, cx| this.open_out_dir(cx))),
                    ),
            )
    }
}
