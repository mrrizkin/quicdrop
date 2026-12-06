use super::*;

use crate::app::AppView;
use crate::model::*;
use crate::theme::Palette;
use crate::widgets::*;
use gpui::prelude::*;
use gpui::{div, px, Div, SharedString};
use qd_daemon::{FileView, TransferView};

impl AppView {
    pub(super) fn file_section(
        &self,
        transfer: &TransferView,
        cx: &mut gpui::Context<Self>,
    ) -> Div {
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
}
