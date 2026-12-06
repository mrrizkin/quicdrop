use super::*;

use crate::app::AppView;
use crate::model::*;
use crate::render::key_value;
use gpui::{div, px, Div};

impl AppView {
    pub(super) fn settings_about(&self, cx: &mut gpui::Context<Self>) -> Div {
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
}
