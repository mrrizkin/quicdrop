use super::*;

use crate::app::AppView;
use crate::model::*;
use crate::render::muted;
use crate::theme::ThemePref;
use gpui::{div, px, Div, SharedString};

impl AppView {
    pub(super) fn settings_general(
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
}
