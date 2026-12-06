use super::*;

use crate::app::AppView;
use crate::model::*;
use crate::render::{muted, strong};
use crate::widgets::*;
use gpui::prelude::*;
use gpui::{div, px, Div};

impl AppView {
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
}
