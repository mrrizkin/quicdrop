//! Modal dialogs: incoming approval, add device, settings, identity linking, mismatch.

use crate::app::{AppView, Modal, Pane};
use crate::model::*;
use crate::render::{hsla_tint, key_value, muted, strong};
use crate::theme::{Palette, ThemePref};
use crate::widgets::*;
use gpui::prelude::*;
use gpui::{div, px, AnyElement, Div, FontWeight, SharedString, Stateful};

impl AppView {
    pub fn pump_pending_inputs(&mut self, window: &mut gpui::Window, cx: &mut gpui::Context<Self>) {
        if let Some(seed) = self.link_label_seed.take() {
            let input = self.link_label.clone();
            input.update(cx, |state, cx| state.set_value(seed, window, cx));
        }
        if let Some(dir) = self.pending_out_dir.take() {
            if let Some(draft) = &self.settings {
                let input = draft.out_dir.clone();
                input.update(cx, |state, cx| state.set_value(dir, window, cx));
            }
        }
    }

    // ---------------------------------------------------------------- approval

    pub fn approval_card(&self, cx: &mut gpui::Context<Self>) -> Div {
        let palette = self.palette;
        let Some(approval) = self.approvals.first().cloned() else {
            return div();
        };
        let name = approval_peer(&approval);
        let id = approval.id.clone();

        let mut files = div()
            .id("approval-files")
            .flex()
            .flex_col()
            .gap(px(1.0))
            .max_h(px(190.0))
            .overflow_y_scroll();
        for file in approval.files.iter().take(80) {
            files = files.child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap(px(12.0))
                    .py(px(3.0))
                    .child(
                        div()
                            .flex_1()
                            .overflow_hidden()
                            .text_size(px(11.5))
                            .text_color(palette.text)
                            .child(file.name.clone()),
                    )
                    .child(
                        div()
                            .text_size(px(10.5))
                            .text_color(palette.text3)
                            .child(fmt_bytes(file.size)),
                    ),
            );
        }
        if approval.files.len() > 80 {
            files = files.child(muted(
                format!("+{} more files", approval.files.len() - 80),
                &palette,
            ));
        }

        let decline = pill("approval-decline", "Decline", Pill::DangerGhost, &palette).on_click(
            cx.listener({
                let id = id.clone();
                move |this, _, _, cx| this.respond_approval(id.clone(), false, false, cx)
            }),
        );
        let once =
            pill("approval-once", "Accept once", Pill::Outline, &palette).on_click(cx.listener({
                let id = id.clone();
                move |this, _, _, cx| this.respond_approval(id.clone(), true, false, cx)
            }));
        let always = pill("approval-always", "Always accept", Pill::Primary, &palette).on_click(
            cx.listener({
                let id = id.clone();
                move |this, _, _, cx| this.respond_approval(id.clone(), true, true, cx)
            }),
        );

        modal_card(&palette, 540.0)
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(11.0))
                    .px(px(16.0))
                    .py(px(14.0))
                    .child(avatar(&name, &approval.peer_id, 34.0, &palette))
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .flex_1()
                            .overflow_hidden()
                            .child(strong(name, &palette))
                            .child(muted(
                                format!(
                                    "id {} · {} files · {}",
                                    short_id(&approval.peer_id),
                                    approval.files.len(),
                                    fmt_bytes(approval.total_bytes)
                                ),
                                &palette,
                            )),
                    )
                    .child(chip("Incoming", palette.warn, palette.warn_bg)),
            )
            .child(divider(palette.sep2))
            .child(div().px(px(16.0)).py(px(10.0)).child(files))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(7.0))
                    .mx(px(16.0))
                    .mb(px(12.0))
                    .p(px(8.0))
                    .rounded(px(6.0))
                    .bg(palette.side)
                    .child(icon("icons/inbox.svg", 12.0, palette.text2))
                    .child(
                        div()
                            .text_size(px(11.0))
                            .text_color(palette.text2)
                            .overflow_hidden()
                            .child(format!(
                                "Saving to {}",
                                if !self.config.out_dir.is_empty() {
                                    self.config.out_dir.clone()
                                } else if !self.status.out_dir.is_empty() {
                                    self.status.out_dir.clone()
                                } else {
                                    "your download folder".to_string()
                                }
                            )),
                    ),
            )
            .child(divider(palette.sep2))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.0))
                    .px(px(16.0))
                    .py(px(12.0))
                    .child(decline)
                    .child(div().flex_1())
                    .child(once)
                    .child(always),
            )
    }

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

    // ---------------------------------------------------------------- settings

    pub fn settings_card(
        &self,
        pane: Pane,
        _window: &mut gpui::Window,
        cx: &mut gpui::Context<Self>,
    ) -> AnyElement {
        let palette = self.palette;
        let Some(draft) = &self.settings else {
            return div().into_any_element();
        };

        let mut nav = div()
            .flex()
            .flex_col()
            .gap(px(2.0))
            .w(px(150.0))
            .flex_shrink_0();
        for item in Pane::ALL {
            let active = item == pane;
            nav = nav.child(
                div()
                    .id(SharedString::from(format!("pane-{}", item.label())))
                    .flex()
                    .items_center()
                    .gap(px(8.0))
                    .h(px(30.0))
                    .px(px(8.0))
                    .rounded(px(6.0))
                    .cursor_pointer()
                    .when(active, |this| this.bg(palette.sel))
                    .hover(|style| style.bg(palette.sel))
                    .text_size(px(11.5))
                    .text_color(if active { palette.text } else { palette.text2 })
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.modal = Some(Modal::Settings(item));
                        if let Some(draft) = &mut this.settings {
                            draft.pane = item;
                        }
                        cx.notify();
                    }))
                    .child(icon(
                        item.icon(),
                        13.0,
                        if active {
                            palette.accent
                        } else {
                            palette.text3
                        },
                    ))
                    .child(item.label()),
            );
        }

        let body = match pane {
            Pane::General => self.settings_general(draft, cx),
            Pane::Files => self.settings_files(draft, cx),
            Pane::Network => self.settings_network(draft, cx),
            Pane::About => self.settings_about(cx),
        };

        let hint = draft.error.clone().unwrap_or_default();
        let hint_color = if draft.error.is_some() {
            palette.err
        } else {
            palette.text3
        };

        modal_card(&palette, 680.0)
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(10.0))
                    .px(px(16.0))
                    .py(px(13.0))
                    .child(icon("icons/sliders.svg", 15.0, palette.text2))
                    .child(
                        div()
                            .flex_1()
                            .text_size(px(13.0))
                            .font_weight(FontWeight::SEMIBOLD)
                            .child("Settings"),
                    )
                    .child(
                        icon_button(
                            "settings-close",
                            "icons/x.svg",
                            13.0,
                            palette.text2,
                            palette.sel,
                        )
                        .on_click(cx.listener(|this, _, _, cx| this.close_modal(cx))),
                    ),
            )
            .child(divider(palette.sep2))
            .child(
                div()
                    .flex()
                    .items_start()
                    .gap(px(12.0))
                    .px(px(12.0))
                    .py(px(12.0))
                    .h(px(408.0))
                    .child(nav)
                    .child(
                        div()
                            .id("settings-pane")
                            .flex()
                            .flex_col()
                            .flex_1()
                            .h_full()
                            .overflow_y_scroll()
                            .pr(px(6.0))
                            .child(body),
                    ),
            )
            .child(divider(palette.sep2))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.0))
                    .px(px(16.0))
                    .py(px(12.0))
                    .child(
                        div()
                            .flex_1()
                            .text_size(px(10.5))
                            .text_color(hint_color)
                            .child(hint),
                    )
                    .child(
                        pill("settings-close-2", "Close", Pill::Outline, &palette)
                            .on_click(cx.listener(|this, _, _, cx| this.close_modal(cx))),
                    )
                    .child(
                        pill("settings-save", "Save", Pill::Primary, &palette).on_click(
                            cx.listener(|this, _, window, cx| this.save_settings(window, cx)),
                        ),
                    ),
            )
            .into_any_element()
    }

    fn settings_general(
        &self,
        draft: &crate::app::SettingsDraft,
        cx: &mut gpui::Context<Self>,
    ) -> Div {
        let palette = self.palette;
        let mut theme_chips = div().flex().items_center().gap(px(4.0));
        for pref in ThemePref::ALL {
            let id = SharedString::from(format!("theme-{}", pref.label()));
            theme_chips = theme_chips.child(
                choice_chip(id, pref.label(), draft.theme == pref, &palette).on_click(cx.listener(
                    move |this, _, _, cx| {
                        if let Some(draft) = &mut this.settings {
                            draft.theme = pref;
                        }
                        cx.notify();
                    },
                )),
            );
        }

        let mut density = div().flex().items_center().gap(px(4.0));
        for (label, compact) in [("Comfortable", false), ("Compact", true)] {
            let id = SharedString::from(format!("density-{label}"));
            density = density.child(
                choice_chip(id, label, draft.compact == compact, &palette).on_click(cx.listener(
                    move |this, _, _, cx| {
                        if let Some(draft) = &mut this.settings {
                            draft.compact = compact;
                        }
                        cx.notify();
                    },
                )),
            );
        }

        let short = if self.status.short_id.is_empty() {
            short_id(&self.status.device_id)
        } else {
            self.status.short_id.clone()
        };
        let copy_id = short.clone();

        div()
            .flex()
            .flex_col()
            .gap(px(12.0))
            .child(
                field("Device name", &palette)
                    .child(gpui_component::input::Input::new(&draft.name)),
            )
            .child(muted(
                "Names can repeat. The id is unique; share it to receive files.",
                &palette,
            ))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.0))
                    .child(
                        div()
                            .text_size(px(11.0))
                            .text_color(palette.text2)
                            .child("Id"),
                    )
                    .child(
                        div()
                            .flex_1()
                            .text_size(px(11.0))
                            .text_color(palette.text)
                            .child(short),
                    )
                    .child(
                        pill("copy-short", "Copy id", Pill::Outline, &palette).on_click(
                            cx.listener(move |this, _, _, cx| {
                                this.copy_to_clipboard(copy_id.clone(), "Id", cx);
                            }),
                        ),
                    ),
            )
            .child(field("Theme", &palette).child(theme_chips))
            .child(field("Density", &palette).child(density))
            .child(
                toggles(&palette)
                    .child(
                        toggle_row(
                            "motion",
                            "Animations",
                            "Slide and fade transitions in the window",
                            draft.motion,
                            &palette,
                        )
                        .on_click(cx.listener(|this, _, _, cx| {
                            if let Some(draft) = &mut this.settings {
                                draft.motion = !draft.motion;
                            }
                            cx.notify();
                        })),
                    )
                    .child(
                        toggle_row(
                            "open-after",
                            "Open folder after receiving",
                            "Reveal finished downloads automatically",
                            draft.open_after,
                            &palette,
                        )
                        .on_click(cx.listener(|this, _, _, cx| {
                            if let Some(draft) = &mut this.settings {
                                draft.open_after = !draft.open_after;
                            }
                            cx.notify();
                        })),
                    ),
            )
    }

    fn settings_files(
        &self,
        draft: &crate::app::SettingsDraft,
        cx: &mut gpui::Context<Self>,
    ) -> Div {
        let palette = self.palette;
        div()
            .flex()
            .flex_col()
            .gap(px(12.0))
            .child(
                field("Save to", &palette).child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(6.0))
                        .child(
                            div()
                                .flex_1()
                                .child(gpui_component::input::Input::new(&draft.out_dir)),
                        )
                        .child(
                            icon_button(
                                "browse-out",
                                "icons/folder.svg",
                                14.0,
                                palette.text2,
                                palette.sel,
                            )
                            .on_click(
                                cx.listener(|this, _, window, cx| this.browse_out_dir(window, cx)),
                            ),
                        ),
                ),
            )
            .child(muted(
                "Finished transfers stay in this window until you clear them.",
                &palette,
            ))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.0))
                    .child(div().flex_1())
                    .child(
                        pill("clear-history", "Clear history", Pill::Outline, &palette)
                            .on_click(cx.listener(|this, _, _, cx| this.clear_history(cx))),
                    ),
            )
    }

    fn settings_network(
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

    fn settings_about(&self, cx: &mut gpui::Context<Self>) -> Div {
        let palette = self.palette;
        let device_id = self.status.device_id.clone();
        let short = if self.status.short_id.is_empty() {
            short_id(&device_id)
        } else {
            self.status.short_id.clone()
        };
        let copy_short = short.clone();
        div()
            .flex()
            .flex_col()
            .gap(px(10.0))
            .child(key_value("Version", self.status.version.clone(), &palette))
            .child(key_value(
                "Platform",
                self.status.platform.clone(),
                &palette,
            ))
            .child(key_value("Device", self.status.name.clone(), &palette))
            .child(key_value("Id", short, &palette))
            .child(key_value("Device id", device_id.clone(), &palette))
            .child(key_value(
                "Config",
                self.status.config_dir.clone(),
                &palette,
            ))
            .child(key_value(
                "API",
                if self.status.api.is_empty() {
                    self.daemon.addr.to_string()
                } else {
                    self.status.api.clone()
                },
                &palette,
            ))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.0))
                    .child(div().flex_1())
                    .child(
                        pill("about-copy-short", "Copy id", Pill::Outline, &palette).on_click(
                            cx.listener(move |this, _, _, cx| {
                                this.copy_to_clipboard(copy_short.clone(), "Id", cx);
                            }),
                        ),
                    )
                    .child(
                        pill("about-copy", "Copy device id", Pill::Outline, &palette).on_click(
                            cx.listener(move |this, _, _, cx| {
                                this.copy_to_clipboard(device_id.clone(), "Device id", cx);
                            }),
                        ),
                    ),
            )
    }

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

// ---------------------------------------------------------------- local widgets

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Pill {
    Primary,
    Outline,
    DangerGhost,
    DangerOutline,
}

pub fn pill(
    id: impl Into<SharedString>,
    label: &str,
    kind: Pill,
    palette: &Palette,
) -> Stateful<Div> {
    let (fg, bg, border) = match kind {
        Pill::Primary => (palette.accent_ink, palette.accent, palette.accent),
        Pill::Outline => (palette.text, palette.panel, palette.sep),
        Pill::DangerGhost => (palette.err, palette.err_bg, palette.err_bg),
        Pill::DangerOutline => (palette.err, palette.panel, palette.err),
    };
    let hover = match kind {
        Pill::Primary => palette.accent2,
        Pill::Outline => palette.side,
        Pill::DangerGhost => hsla_tint(palette.err_bg, 0.7),
        Pill::DangerOutline => palette.err_bg,
    };
    div()
        .id(id.into())
        .flex()
        .items_center()
        .justify_center()
        .h(px(28.0))
        .px(px(11.0))
        .rounded(px(6.0))
        .bg(bg)
        .border_1()
        .border_color(border)
        .text_size(px(11.5))
        .font_weight(FontWeight::MEDIUM)
        .text_color(fg)
        .cursor_pointer()
        .hover(move |style| style.bg(hover))
        .child(label.to_string())
}

fn choice_chip(
    id: impl Into<SharedString>,
    label: impl Into<SharedString>,
    selected: bool,
    palette: &Palette,
) -> Stateful<Div> {
    div()
        .id(id.into())
        .flex()
        .items_center()
        .justify_center()
        .h(px(26.0))
        .px(px(9.0))
        .rounded(px(6.0))
        .border_1()
        .border_color(if selected {
            palette.accent
        } else {
            palette.sep
        })
        .bg(if selected { palette.sel } else { palette.panel })
        .text_size(px(11.0))
        .text_color(if selected {
            palette.text
        } else {
            palette.text2
        })
        .cursor_pointer()
        .hover(|style| style.bg(palette.side))
        .child(label.into())
}

fn toggle_row(
    id: impl Into<SharedString>,
    title: &str,
    detail: &str,
    checked: bool,
    palette: &Palette,
) -> Stateful<Div> {
    div()
        .id(id.into())
        .flex()
        .items_center()
        .gap(px(9.0))
        .py(px(4.0))
        .cursor_pointer()
        .child(
            div()
                .flex()
                .items_center()
                .justify_center()
                .size(px(15.0))
                .rounded(px(4.0))
                .border_1()
                .border_color(if checked { palette.accent } else { palette.sep })
                .bg(if checked {
                    palette.accent
                } else {
                    palette.panel
                })
                .children(checked.then(|| icon("icons/check.svg", 10.0, palette.accent_ink))),
        )
        .child(
            div()
                .flex()
                .flex_col()
                .child(
                    div()
                        .text_size(px(11.5))
                        .text_color(palette.text)
                        .child(title.to_string()),
                )
                .child(
                    div()
                        .text_size(px(10.5))
                        .text_color(palette.text3)
                        .child(detail.to_string()),
                ),
        )
}

fn toggles(palette: &Palette) -> Div {
    div()
        .flex()
        .flex_col()
        .gap(px(2.0))
        .p(px(8.0))
        .rounded(px(8.0))
        .bg(palette.side)
}

fn modal_card(palette: &Palette, width: f32) -> Div {
    div()
        .flex()
        .flex_col()
        .w(px(width))
        .max_h(px(620.0))
        .rounded(px(12.0))
        .bg(palette.panel)
        .border_1()
        .border_color(palette.sep)
        .shadow_lg()
        .overflow_hidden()
}
