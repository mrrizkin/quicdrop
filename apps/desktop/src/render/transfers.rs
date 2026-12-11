use super::*;

use crate::app::AppView;
use crate::model::*;
use crate::widgets::*;
use gpui::prelude::*;
use gpui::{div, px, AnyElement, Div, SharedString};
use qd_daemon::{Direction, TransferView};

impl AppView {
    pub(super) fn transfer_card(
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
}
