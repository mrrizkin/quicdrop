use super::*;

use crate::app::AppView;
use crate::model::*;
use crate::render::muted;
use gpui::{div, px, Div, SharedString};

impl AppView {
    pub(super) fn settings_network(
        &self,
        draft: &crate::app::SettingsDraft,
        cx: &mut gpui::Context<Self>,
    ) -> Div {
        let palette = self.palette;

        let mut policy = div().flex().items_center().gap(px(4.0));
        for option in PolicyView::ALL {
            policy = policy.child(
                choice_chip(
                    SharedString::from(format!("policy-{}", option.label())),
                    option.label(),
                    draft.policy == option,
                    &palette,
                )
                .on_click(cx.listener(move |this, _, _, cx| {
                    if let Some(draft) = &mut this.settings {
                        draft.policy = option;
                    }
                    cx.notify();
                })),
            );
        }

        let mut concurrency = div().flex().items_center().gap(px(4.0));
        for value in [2usize, 4, 8, 12, 16] {
            concurrency = concurrency.child(
                choice_chip(
                    SharedString::from(format!("concurrency-{value}")),
                    value.to_string(),
                    draft.concurrency == value,
                    &palette,
                )
                .on_click(cx.listener(move |this, _, _, cx| {
                    if let Some(draft) = &mut this.settings {
                        draft.concurrency = value;
                    }
                    cx.notify();
                })),
            );
        }

        let mut interval = div().flex().items_center().gap(px(4.0));
        for (value, label) in [(30u64, "30s"), (60, "60s"), (120, "2m"), (300, "5m")] {
            interval = interval.child(
                choice_chip(
                    SharedString::from(format!("probe-interval-{value}")),
                    label,
                    draft.probe_interval == value,
                    &palette,
                )
                .on_click(cx.listener(move |this, _, _, cx| {
                    if let Some(draft) = &mut this.settings {
                        draft.probe_interval = value;
                    }
                    cx.notify();
                })),
            );
        }

        let mut probe_concurrency = div().flex().items_center().gap(px(4.0));
        for value in [1usize, 2, 4] {
            probe_concurrency = probe_concurrency.child(
                choice_chip(
                    SharedString::from(format!("probe-concurrency-{value}")),
                    value.to_string(),
                    draft.probe_concurrency == value,
                    &palette,
                )
                .on_click(cx.listener(move |this, _, _, cx| {
                    if let Some(draft) = &mut this.settings {
                        draft.probe_concurrency = value;
                    }
                    cx.notify();
                })),
            );
        }

        let mut addrs = div().flex().flex_wrap().gap(px(4.0));
        for ip in &self.status.local_addrs {
            let target = format!("{ip}:{}", self.status.quic_port);
            let label = format!("{ip}");
            let tailscale = is_tailscale(ip);
            addrs = addrs.child(
                div()
                    .id(SharedString::from(format!("addr-{ip}")))
                    .flex()
                    .items_center()
                    .gap(px(5.0))
                    .h(px(20.0))
                    .px(px(6.0))
                    .rounded(px(5.0))
                    .bg(palette.side)
                    .border_1()
                    .border_color(palette.sep2)
                    .text_size(px(10.5))
                    .text_color(palette.text2)
                    .cursor_pointer()
                    .hover(|style| style.bg(palette.sel))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.copy_to_clipboard(target.clone(), "Address", cx);
                    }))
                    .child(label)
                    .children(tailscale.then(|| chip("tailscale", palette.accent, palette.sel))),
            );
        }

        div()
            .flex()
            .flex_col()
            .gap(px(12.0))
            .child(field("Unknown devices", &palette).child(policy))
            .child(muted(draft.policy.detail(), &palette))
            .child(field("Parallel streams", &palette).child(concurrency))
            .child(
                toggle_row(
                    "probe-enabled",
                    "Check saved addresses reachability",
                    "Probe pinned addresses in the background",
                    draft.probe_enabled,
                    &palette,
                )
                .on_click(cx.listener(|this, _, _, cx| {
                    if let Some(draft) = &mut this.settings {
                        draft.probe_enabled = !draft.probe_enabled;
                    }
                    cx.notify();
                })),
            )
            .child(field("Probe interval", &palette).child(interval))
            .child(field("Max concurrent probes", &palette).child(probe_concurrency))
            .child(divider(palette.sep2))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(2.0))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_between()
                            .child(muted("QUIC", &palette))
                            .child(
                                div()
                                    .text_size(px(11.0))
                                    .text_color(palette.text)
                                    .child(format!("udp/{}", self.status.quic_port)),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_between()
                            .child(muted("Discovery", &palette))
                            .child(
                                div()
                                    .text_size(px(11.0))
                                    .text_color(palette.text)
                                    .child(format!("udp/{}", self.status.discovery_port)),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(px(3.0))
                            .py(px(3.0))
                            .child(muted("Local", &palette))
                            .child(addrs),
                    ),
            )
    }
}
