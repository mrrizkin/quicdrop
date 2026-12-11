use super::*;

use crate::app::AppView;
use crate::render::muted;
use gpui::{div, px, Div};

impl AppView {
    pub(super) fn settings_files(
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
}
