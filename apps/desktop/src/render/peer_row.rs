use super::*;

use crate::app::AppView;
use crate::model::*;
use crate::widgets::*;
use gpui::prelude::*;
use gpui::{div, px, AnyElement, SharedString};

impl AppView {
    pub(super) fn peer_row(&self, row: &Row, cx: &mut gpui::Context<Self>) -> AnyElement {
        let palette = self.palette;
        let selected = self.selected.as_deref() == Some(row.key.as_str());
        let key = row.key.clone();
        let addr = row.addr.clone();
        let send_row = row.clone();

        let mut lines = div()
            .flex()
            .flex_col()
            .flex_1()
            .overflow_hidden()
            .gap(px(1.0))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(5.0))
                    .child(
                        div()
                            .text_size(px(12.5))
                            .font_weight(FontWeight::MEDIUM)
                            .whitespace_nowrap()
                            .overflow_hidden()
                            .child(device_label(row)),
                    )
                    .children(
                        row.trusted
                            .then(|| icon("icons/shield.svg", 11.0, palette.ok)),
                    ),
            )
            .child(
                div()
                    .text_size(px(10.5))
                    .text_color(palette.text3)
                    .overflow_hidden()
                    .child(format!("via {}", row.addr)),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(6.0))
                    .child(
                        div()
                            .flex_1()
                            .text_size(px(10.0))
                            .text_color(palette.text3)
                            .whitespace_nowrap()
                            .overflow_hidden()
                            .child(if row.device_id.is_empty() {
                                if row.manual {
                                    format!("saved · {}", row.state.label())
                                } else {
                                    row.platform.clone()
                                }
                            } else {
                                let mut text = short_id(&row.device_id);
                                if !row.platform.is_empty() {
                                    text.push_str(" · ");
                                    text.push_str(&row.platform);
                                }
                                text
                            }),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(2.0))
                            .child({
                                let row = send_row.clone();
                                icon_button(
                                    SharedString::from(format!("row-files-{key}")),
                                    "icons/upload.svg",
                                    12.0,
                                    palette.text3,
                                    palette.sep2,
                                )
                                .on_click(cx.listener(
                                    move |this, _, window, cx| {
                                        this.pick_files(row.clone(), cx, window);
                                    },
                                ))
                            })
                            .child({
                                let row = send_row.clone();
                                icon_button(
                                    SharedString::from(format!("row-folders-{key}")),
                                    "icons/folder.svg",
                                    12.0,
                                    palette.text3,
                                    palette.sep2,
                                )
                                .on_click(cx.listener(
                                    move |this, _, window, cx| {
                                        this.pick_folders(row.clone(), cx, window);
                                    },
                                ))
                            })
                            .children(row.manual.then(|| {
                                let addr = addr.clone();
                                icon_button(
                                    SharedString::from(format!("row-remove-{key}")),
                                    "icons/trash.svg",
                                    12.0,
                                    palette.text3,
                                    palette.sep2,
                                )
                                .on_click(cx.listener(
                                    move |this, _, _, cx| {
                                        this.remove_address(&addr, cx);
                                    },
                                ))
                            }))
                            .children((row.manual && row.device_id.is_empty()).then(|| {
                                let addr = addr.clone();
                                icon_button(
                                    SharedString::from(format!("row-link-{key}")),
                                    "icons/link.svg",
                                    12.0,
                                    palette.text3,
                                    palette.sep2,
                                )
                                .on_click(cx.listener(
                                    move |this, _, window, cx| {
                                        this.open_manual_link(&addr, window, cx);
                                    },
                                ))
                            })),
                    ),
            );

        if selected {
            lines = lines.child(
                div()
                    .text_size(px(10.0))
                    .text_color(palette.accent)
                    .child("Selected · drop files here"),
            );
        }

        let row_id = SharedString::from(format!("peer-{key}"));
        let select_key = key.clone();
        div()
            .id(row_id)
            .flex()
            .items_start()
            .gap(px(9.0))
            .px(px(6.0))
            .py(px(6.0))
            .mb(px(1.0))
            .rounded(px(7.0))
            .cursor_pointer()
            .when(selected, |this| this.bg(palette.sel))
            .hover(|style| {
                style.bg(if selected {
                    palette.sel
                } else {
                    palette.chrome
                })
            })
            .on_click(cx.listener(move |this, _, _, cx| this.select_peer(&select_key, cx)))
            .child(avatar(&row.name, &row.device_id_or_addr(), 28.0, &palette))
            .child(lines)
            .into_any_element()
    }
}

impl Row {
    fn device_id_or_addr(&self) -> String {
        if self.device_id.is_empty() {
            self.addr.clone()
        } else {
            self.device_id.clone()
        }
    }
}
