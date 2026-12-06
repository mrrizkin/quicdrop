use super::*;

use crate::app::AppView;
use crate::widgets::*;
use gpui::prelude::*;
use gpui::{div, px, Div};
use qd_daemon::{TransferStatus, TransferView};

impl AppView {
    // ---------------------------------------------------------------- main pane
    pub(super) fn main(&mut self, window: &mut gpui::Window, cx: &mut gpui::Context<Self>) -> Div {
        let palette = self.palette;
        let selected = self.selected_row();
        let can_send = selected.is_some();
        let count = self.transfers.len();

        div()
            .flex()
            .flex_col()
            .flex_1()
            .h_full()
            .overflow_hidden()
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(10.0))
                    .h(px(52.0))
                    .px(px(16.0))
                    .border_b_1()
                    .border_color(palette.sep2)
                    .child(
                        div()
                            .text_size(px(15.0))
                            .font_weight(FontWeight::SEMIBOLD)
                            .child("Transfers"),
                    )
                    .child(div().text_size(px(11.5)).text_color(palette.text3).child(
                        if count == 0 {
                            String::new()
                        } else {
                            count.to_string()
                        },
                    ))
                    .child(div().flex_1())
                    .child(
                        div().w(px(190.0)).child(
                            gpui_component::input::Input::new(&self.filter)
                                .cleanable(true)
                                .h(px(28.0)),
                        ),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(4.0))
                            .child({
                                let row = selected.clone();
                                icon_button(
                                    "send-files",
                                    "icons/upload.svg",
                                    15.0,
                                    if can_send {
                                        palette.accent
                                    } else {
                                        palette.text3
                                    },
                                    palette.sel,
                                )
                                .when(!can_send, |this| this.opacity(0.5))
                                .on_click(cx.listener(
                                    move |this, _, window, cx| {
                                        if let Some(row) = row.clone() {
                                            this.pick_files(row, cx, window);
                                        }
                                    },
                                ))
                            })
                            .child({
                                let row = selected.clone();
                                icon_button(
                                    "send-folders",
                                    "icons/folder.svg",
                                    15.0,
                                    if can_send {
                                        palette.accent
                                    } else {
                                        palette.text3
                                    },
                                    palette.sel,
                                )
                                .when(!can_send, |this| this.opacity(0.5))
                                .on_click(cx.listener(
                                    move |this, _, window, cx| {
                                        if let Some(row) = row.clone() {
                                            this.pick_folders(row, cx, window);
                                        }
                                    },
                                ))
                            }),
                    )
                    .child({
                        let transfer = self
                            .transfers
                            .iter()
                            .find(|t| t.status == TransferStatus::Active);
                        let _ = transfer;
                        div()
                    }),
            )
            .child(self.transfer_scroll(window, cx))
    }

    pub(super) fn transfer_scroll(
        &mut self,
        window: &mut gpui::Window,
        cx: &mut gpui::Context<Self>,
    ) -> gpui::Stateful<Div> {
        let palette = self.palette;
        let query = self.filter_query.trim().to_lowercase();
        let transfers: Vec<TransferView> = self.transfers.clone();

        let mut rates: std::collections::HashMap<String, f64> = std::collections::HashMap::new();
        for transfer in &transfers {
            rates.insert(transfer.id.clone(), self.speeds.rate(transfer));
        }

        let visible: Vec<TransferView> = transfers
            .into_iter()
            .filter(|transfer| {
                query.is_empty()
                    || transfer.peer_name.to_lowercase().contains(&query)
                    || transfer
                        .files
                        .iter()
                        .any(|file| file.name.to_lowercase().contains(&query))
            })
            .collect();

        let mut list = div().flex().flex_col().gap(px(8.0)).w_full();

        if visible.is_empty() {
            let hint = if query.is_empty() {
                "Send files to a device from the sidebar, or drop them on a device row."
            } else {
                "No transfer matches this filter."
            };
            list = list.child(
                div()
                    .flex()
                    .flex_col()
                    .items_center()
                    .justify_center()
                    .gap(px(10.0))
                    .pt(px(90.0))
                    .child(icon("icons/inbox.svg", 34.0, palette.text3))
                    .child(div().text_size(px(13.0)).text_color(palette.text2).child(
                        if query.is_empty() {
                            "Nothing yet."
                        } else {
                            "No matches."
                        },
                    ))
                    .child(
                        div()
                            .max_w(px(360.0))
                            .text_size(px(11.5))
                            .text_color(palette.text3)
                            .text_center()
                            .child(hint),
                    ),
            );
        }

        for transfer in &visible {
            let rate = rates.get(&transfer.id).copied().unwrap_or(0.0);
            list = list.child(self.transfer_card(transfer, rate, window, cx));
        }

        div()
            .id("transfer-scroll")
            .flex_1()
            .overflow_y_scroll()
            .p(px(14.0))
            .child(list)
    }
}
