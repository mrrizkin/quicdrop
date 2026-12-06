//! Window chrome, sidebar, and the transfers list.

use crate::app::{AppView, ToastTone};
use crate::model::*;
use crate::theme::Palette;
use crate::widgets::*;
use gpui::prelude::*;
use gpui::{div, px, AnyElement, Div, ExternalPaths, FontWeight, Hsla, MouseButton, SharedString};
use qd_daemon::{Direction, FileView, TransferStatus, TransferView};

const SIDEBAR_W: f32 = 268.0;

impl AppView {
    fn shell(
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

    // ---------------------------------------------------------------- sidebar

    fn sidebar(&self, cx: &mut gpui::Context<Self>) -> Div {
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
                            .text_size(px(12.5))
                            .font_weight(FontWeight::BOLD)
                            .child("Q"),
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
                        .on_click(cx.listener(|this, _, _, cx| this.toggle_theme(cx))),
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

    fn peer_row(&self, row: &Row, cx: &mut gpui::Context<Self>) -> AnyElement {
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

    // ---------------------------------------------------------------- main pane

    fn main(&mut self, window: &mut gpui::Window, cx: &mut gpui::Context<Self>) -> Div {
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

    fn transfer_scroll(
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

    fn transfer_card(
        &self,
        transfer: &TransferView,
        rate: f64,
        _window: &mut gpui::Window,
        cx: &mut gpui::Context<Self>,
    ) -> Div {
        let palette = self.palette;
        let phase = transfer_phase(transfer);
        let incoming = transfer.direction == Direction::In;
        let ratio = if transfer.total_bytes == 0 {
            0.0
        } else {
            (transfer.transferred as f64 / transfer.total_bytes as f64) as f32
        };
        let (phase_fg, phase_bg) = match phase {
            Phase::Active | Phase::Verifying | Phase::Waiting => (palette.accent, palette.sel),
            Phase::Done => (palette.ok, palette.ok_bg),
            Phase::Failed => (palette.err, palette.err_bg),
            Phase::Declined | Phase::Cancelled => (palette.warn, palette.warn_bg),
        };
        let id = transfer.id.clone();

        let mut header_meta: Vec<AnyElement> = Vec::new();
        if phase.is_running() {
            if let Some(rate) = fmt_rate(rate) {
                header_meta.push(
                    div()
                        .text_size(px(11.0))
                        .text_color(palette.text2)
                        .child(rate)
                        .into_any_element(),
                );
            }
            if transfer.total_bytes > transfer.transferred && rate > 0.0 {
                let eta = (transfer.total_bytes - transfer.transferred) as f64 / rate;
                if let Some(eta) = fmt_eta(eta) {
                    header_meta.push(
                        div()
                            .text_size(px(11.0))
                            .text_color(palette.text3)
                            .child(eta)
                            .into_any_element(),
                    );
                }
            }
        } else if phase == Phase::Done {
            if let Some(done) = transfer.finished_at {
                header_meta.push(
                    div()
                        .text_size(px(11.0))
                        .text_color(palette.text3)
                        .child(time_ago(done))
                        .into_any_element(),
                );
            }
        }

        let cancel = phase.is_running().then(|| {
            let id = id.clone();
            icon_button(
                SharedString::from(format!("cancel-{id}")),
                "icons/stop.svg",
                13.0,
                palette.text2,
                palette.err_bg,
            )
            .on_click(cx.listener(move |this, _, _, cx| {
                this.cancel_transfer(id.clone(), cx);
            }))
        });

        let reveal = (phase == Phase::Done && incoming).then(|| {
            icon_button(
                "reveal",
                "icons/folder.svg",
                13.0,
                palette.text2,
                palette.sel,
            )
            .on_click(cx.listener(|this, _, _, cx| this.open_out_dir(cx)))
        });

        let mut meta = div()
            .flex()
            .items_center()
            .gap(px(8.0))
            .child(
                div()
                    .text_size(px(11.0))
                    .text_color(palette.text2)
                    .child(format!(
                        "{} / {}",
                        fmt_bytes(transfer.transferred),
                        fmt_bytes(transfer.total_bytes)
                    )),
            )
            .child(dot(palette.sep, 3.0))
            .child(
                div()
                    .text_size(px(11.0))
                    .text_color(palette.text3)
                    .child(format!("{:.0}%", ratio * 100.0)),
            );

        if transfer.files.len() > 1 {
            meta = meta.child(dot(palette.sep, 3.0)).child(
                div()
                    .text_size(px(11.0))
                    .text_color(palette.text3)
                    .child(format!("{} files", transfer.files.len())),
            );
        }
        if let Some(avg) = transfer.avg_bps {
            if avg > 0 {
                meta = meta.child(dot(palette.sep, 3.0)).child(
                    div()
                        .text_size(px(11.0))
                        .text_color(palette.text3)
                        .child(format!("avg {}", fmt_rate(avg as f64).unwrap_or_default())),
                );
            }
        }
        if let Some(duration) = transfer.duration_ms {
            if !phase.is_running() && duration > 0 {
                meta = meta.child(dot(palette.sep, 3.0)).child(
                    div()
                        .text_size(px(11.0))
                        .text_color(palette.text3)
                        .child(fmt_duration(duration)),
                );
            }
        }

        let mut card = div()
            .flex()
            .flex_col()
            .gap(px(8.0))
            .p(px(12.0))
            .rounded(px(10.0))
            .bg(palette.panel)
            .border_1()
            .border_color(palette.sep2)
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(10.0))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_center()
                            .size(px(28.0))
                            .rounded_full()
                            .bg(if incoming { palette.ok_bg } else { palette.sel })
                            .child(icon(
                                if incoming {
                                    "icons/download.svg"
                                } else {
                                    "icons/upload.svg"
                                },
                                14.0,
                                if incoming { palette.ok } else { palette.accent },
                            )),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .flex_1()
                            .overflow_hidden()
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap(px(6.0))
                                    .child(
                                        div()
                                            .text_size(px(13.0))
                                            .font_weight(FontWeight::MEDIUM)
                                            .overflow_hidden()
                                            .child(if transfer.peer_name.is_empty() {
                                                short_id(&transfer.peer_id)
                                            } else {
                                                transfer.peer_name.clone()
                                            }),
                                    )
                                    .child(icon(
                                        if incoming {
                                            "icons/download.svg"
                                        } else {
                                            "icons/upload.svg"
                                        },
                                        10.0,
                                        palette.text3,
                                    ))
                                    .child(chip(phase.label(), phase_fg, phase_bg)),
                            )
                            .child(
                                div()
                                    .text_size(px(10.5))
                                    .text_color(palette.text3)
                                    .overflow_hidden()
                                    .child(match (incoming, transfer.peer_addr.clone()) {
                                        (true, _) => "incoming".to_string(),
                                        (false, Some(addr)) => format!("to {addr}"),
                                        (false, None) => "outgoing".to_string(),
                                    }),
                            ),
                    )
                    .children(header_meta)
                    .children(cancel)
                    .children(reveal),
            );

        if phase.is_running() || phase == Phase::Done || phase == Phase::Failed {
            card = card.child(progress(
                ratio,
                if phase == Phase::Failed {
                    palette.err
                } else {
                    palette.accent
                },
                palette.sep2,
                5.0,
            ));
        }

        card = card.child(meta);

        if let Some(error) = &transfer.error {
            card = card.child(
                div()
                    .flex()
                    .items_start()
                    .gap(px(6.0))
                    .child(icon("icons/alert.svg", 12.0, palette.err))
                    .child(
                        div()
                            .text_size(px(11.0))
                            .text_color(palette.err)
                            .child(error.clone()),
                    ),
            );
        }

        if !transfer.files.is_empty() && (phase != Phase::Cancelled) {
            card = card.child(self.file_section(transfer, cx));
        }

        card
    }

    fn file_section(&self, transfer: &TransferView, cx: &mut gpui::Context<Self>) -> Div {
        let palette = self.palette;
        let open = self.expanded.contains(&transfer.id);
        let total = transfer.files.len();
        let indicator = if open { "Hide files" } else { "Show files" };
        let id = transfer.id.clone();
        let _ = cx;

        let mut column = div().flex().flex_col().gap(px(2.0)).pt(px(2.0));

        if let Some(root) = folder_root(transfer) {
            column = column.child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(6.0))
                    .child(icon("icons/folder.svg", 12.0, palette.text2))
                    .child(
                        div()
                            .text_size(px(11.5))
                            .font_weight(FontWeight::MEDIUM)
                            .child(root),
                    ),
            );
        }

        let indices = sorted_file_indices(&transfer.files);
        let phases = [
            (FilePhase::Active, "In progress"),
            (FilePhase::Queue, "Queued"),
            (FilePhase::Done, "Done"),
            (FilePhase::Failed, "Failed"),
        ];
        let limit = if open { 200 } else { 4 };
        for (phase, label) in phases {
            let matching: Vec<usize> = indices
                .iter()
                .copied()
                .filter(|&index| file_phase(&transfer.files[index]) == phase)
                .collect();
            if matching.is_empty() {
                continue;
            }
            // Collapsed cards only show the leading phase, which is where work is happening.
            if !open && phase != FilePhase::Active && phase != FilePhase::Failed {
                continue;
            }
            column = column.child(div().flex().items_center().gap(px(6.0)).mt(px(4.0)).child(
                tiny_label(format!("{label} · {}", matching.len()), palette.text3),
            ));
            for &index in matching.iter().take(limit) {
                let file = &transfer.files[index];
                column = column.child(self.file_row(file, &palette));
            }
            if matching.len() > limit {
                column = column.child(
                    div()
                        .text_size(px(10.5))
                        .text_color(palette.text3)
                        .child(format!("+{} more", matching.len() - limit)),
                );
            }
        }

        div()
            .flex()
            .flex_col()
            .gap(px(2.0))
            .child(
                div()
                    .id(SharedString::from(format!("files-toggle-{id}")))
                    .flex()
                    .items_center()
                    .gap(px(4.0))
                    .w(px(96.0))
                    .cursor_pointer()
                    .text_size(px(10.5))
                    .text_color(palette.text2)
                    .hover(|style| style.text_color(palette.accent))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        if !this.expanded.remove(&id) {
                            this.expanded.insert(id.clone());
                        }
                        cx.notify();
                    }))
                    .child(indicator)
                    .child(format!("({total})")),
            )
            .child(column)
    }

    fn file_row(&self, file: &FileView, palette: &Palette) -> Div {
        let phase = file_phase(file);
        let (tint, glyph) = match phase {
            FilePhase::Done => (palette.ok, "icons/check.svg"),
            FilePhase::Failed => (palette.err, "icons/alert.svg"),
            FilePhase::Active => (palette.accent, "icons/file.svg"),
            FilePhase::Queue => (palette.text3, "icons/file.svg"),
        };
        let ratio = if file.size == 0 {
            if file.ok == Some(true) {
                1.0
            } else {
                0.0
            }
        } else {
            (file.done as f32 / file.size as f32).clamp(0.0, 1.0)
        };

        let mut row = div()
            .flex()
            .items_center()
            .gap(px(6.0))
            .h(px(20.0))
            .child(icon(glyph, 11.0, tint))
            .child(
                div()
                    .flex_1()
                    .overflow_hidden()
                    .text_size(px(11.0))
                    .text_color(if phase == FilePhase::Failed {
                        palette.err
                    } else {
                        palette.text2
                    })
                    .child(file.name.clone()),
            );

        if phase == FilePhase::Active {
            row = row.child(div().w(px(90.0)).child(progress(
                ratio,
                palette.accent,
                palette.sep2,
                3.0,
            )));
        }

        row.child(
            div()
                .text_size(px(10.5))
                .text_color(palette.text3)
                .child(match phase {
                    FilePhase::Active => {
                        format!("{} / {}", fmt_bytes(file.done), fmt_bytes(file.size))
                    }
                    _ => fmt_bytes(file.size),
                }),
        )
    }

    // ---------------------------------------------------------------- overlay bits

    fn toast_overlay(&self) -> Option<Div> {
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

    fn modal_overlay(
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

impl Row {
    fn device_id_or_addr(&self) -> String {
        if self.device_id.is_empty() {
            self.addr.clone()
        } else {
            self.device_id.clone()
        }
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
