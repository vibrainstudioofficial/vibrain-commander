use crate::fs::entry::format_size_human;
use crate::fs::ops::ConflictDecision;
use crate::state::job::ActiveJob;
use crate::theme::{self, Palette};
use crate::ui::modals::JobModalOutcome;
use crate::ui::{material_button, show_material_dialog, ButtonStyle};
use egui::{Align2, Context, Key, Rect, RichText, Rounding, Vec2};

pub fn show_progress_modal(ctx: &Context, job: &ActiveJob, pal: &Palette) -> JobModalOutcome {
    let mut outcome = JobModalOutcome::None;

    if let Some(ref conflict) = job.pending_conflict {
        if ctx.input(|i| i.key_pressed(Key::Escape)) {
            return JobModalOutcome::ConflictResponse(ConflictDecision::Cancel);
        }

        show_material_dialog(
            ctx,
            "modal_conflict",
            "File Already Exists",
            theme::GOOGLE_AMBER,
            pal,
            560.0,
            |ui| {
                ui.label(
                    RichText::new("A file with the same name already exists at the destination:")
                        .color(pal.text_secondary),
                );
                ui.add_space(8.0);
                egui::Frame::none()
                    .fill(pal.surface_alt)
                    .rounding(Rounding::ZERO)
                    .stroke(egui::Stroke::new(1.0_f32, pal.border))
                    .inner_margin(egui::Margin::symmetric(10.0, 8.0))
                    .show(ui, |ui| {
                        ui.label(
                            RichText::new(format!("Source: {}", conflict.src.display()))
                                .font(theme::mono_font(12.5))
                                .color(pal.text_primary),
                        );
                        ui.label(
                            RichText::new(format!("Target: {}", conflict.dst.display()))
                                .font(theme::mono_font(12.5))
                                .color(pal.text_primary),
                        );
                        ui.add_space(4.0);
                        ui.label(
                            RichText::new(format!(
                                "Existing: {}   ·   New: {}",
                                format_size_human(conflict.dst_size),
                                format_size_human(conflict.src_size)
                            ))
                            .font(theme::ui_font(12.5))
                            .color(pal.text_secondary),
                        );
                    });

                ui.add_space(14.0);
                ui.horizontal_wrapped(|ui| {
                    if material_button(ui, "Overwrite", ButtonStyle::Danger, false, pal).clicked() {
                        outcome = JobModalOutcome::ConflictResponse(ConflictDecision::Overwrite);
                    }
                    if material_button(ui, "Overwrite All", ButtonStyle::Tonal, false, pal).clicked()
                    {
                        outcome = JobModalOutcome::ConflictResponse(ConflictDecision::OverwriteAll);
                    }
                    if material_button(ui, "Skip", ButtonStyle::Tonal, false, pal).clicked() {
                        outcome = JobModalOutcome::ConflictResponse(ConflictDecision::Skip);
                    }
                    if material_button(ui, "Skip All", ButtonStyle::Tonal, false, pal).clicked() {
                        outcome = JobModalOutcome::ConflictResponse(ConflictDecision::SkipAll);
                    }
                    if material_button(ui, "Cancel", ButtonStyle::Outlined, false, pal).clicked() {
                        outcome = JobModalOutcome::ConflictResponse(ConflictDecision::Cancel);
                    }
                });
            },
        );
        return outcome;
    }

    if ctx.input(|i| i.key_pressed(Key::Escape)) {
        return JobModalOutcome::CancelJob;
    }

    show_material_dialog(
        ctx,
        "modal_progress",
        job.title(),
        theme::GOOGLE_BLUE,
        pal,
        500.0,
        |ui| {
            let item_label = if job.current_item.is_empty() {
                "Scanning files...".to_string()
            } else {
                job.current_item.clone()
            };
            ui.label(
                RichText::new(item_label)
                    .font(theme::mono_font(12.5))
                    .color(pal.text_secondary),
            );
            ui.add_space(10.0);

            // Smooth rounded Google Material progress bar
            let frac = job.progress_fraction();
            let bar_w = ui.available_width();
            let (bar_rect, _) =
                ui.allocate_exact_size(Vec2::new(bar_w, 12.0), egui::Sense::hover());
            ui.painter()
                .rect_filled(bar_rect, Rounding::ZERO, pal.surface_chip);
            let fill_rect = Rect::from_min_size(
                bar_rect.min,
                Vec2::new((bar_rect.width() * frac).max(8.0 * frac), bar_rect.height()),
            );
            ui.painter()
                .rect_filled(fill_rect, Rounding::ZERO, theme::GOOGLE_BLUE_LIGHT);

            ui.add_space(8.0);
            ui.horizontal(|ui| {
                let stats = if job.total_bytes > 0 {
                    format!(
                        "{} / {} files  ·  {} / {}",
                        job.done_files,
                        job.total_files,
                        format_size_human(job.done_bytes),
                        format_size_human(job.total_bytes)
                    )
                } else if job.total_files > 0 {
                    format!("{} / {} items", job.done_files, job.total_files)
                } else {
                    format!(
                        "{} files ({})",
                        job.done_files,
                        format_size_human(job.done_bytes)
                    )
                };
                ui.label(RichText::new(stats).color(pal.text_secondary));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(
                        RichText::new(format!("{}%", (frac * 100.0) as u32))
                            .color(pal.active_ring)
                            .strong(),
                    );
                });
            });

            ui.add_space(14.0);
            ui.horizontal(|ui| {
                if material_button(ui, "Cancel (Esc)", ButtonStyle::Tonal, false, pal).clicked() {
                    outcome = JobModalOutcome::CancelJob;
                }
            });
        },
    );

    let _ = Align2::CENTER_CENTER;
    outcome
}
