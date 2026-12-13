use crate::action::PaneSide;
use crate::fs::drives::DriveInfo;
use crate::fs::entry::format_size_human;
use crate::theme::{self, Palette};
use crate::ui::modals::ModalOutcome;
use crate::ui::show_material_dialog;
use egui::{Align2, Context, Key, Pos2, Rect, RichText, Rounding, Sense, Stroke, Vec2};

pub fn show_drive_picker(
    ctx: &Context,
    side: PaneSide,
    drives: &[DriveInfo],
    cursor: &mut usize,
    pal: &Palette,
) -> ModalOutcome {
    let mut outcome = ModalOutcome::None;

    if ctx.input(|i| i.key_pressed(Key::Escape)) {
        return ModalOutcome::Close;
    }

    if !drives.is_empty() {
        ctx.input(|i| {
            if i.key_pressed(Key::ArrowUp) && *cursor > 0 {
                *cursor -= 1;
            }
            if i.key_pressed(Key::ArrowDown) && *cursor + 1 < drives.len() {
                *cursor += 1;
            }
            if i.key_pressed(Key::Enter) {
                outcome = ModalOutcome::PickDrive {
                    side,
                    root: drives[*cursor].root.clone(),
                };
            }
            for ev in &i.events {
                if let egui::Event::Text(txt) = ev {
                    if let Some(ch) = txt.chars().next() {
                        let upper = ch.to_ascii_uppercase();
                        if let Some(d) = drives.iter().find(|d| d.letter == upper) {
                            outcome = ModalOutcome::PickDrive {
                                side,
                                root: d.root.clone(),
                            };
                        }
                    }
                }
            }
        });
    }

    if !matches!(outcome, ModalOutcome::None) {
        return outcome;
    }

    let title = match side {
        PaneSide::Left => "Select Drive — Left Panel (Alt+F1)",
        PaneSide::Right => "Select Drive — Right Panel (Alt+F2)",
    };

    show_material_dialog(
        ctx,
        "modal_drive_picker",
        title,
        theme::GOOGLE_BLUE,
        pal,
        460.0,
        |ui| {
            ui.label(
                RichText::new("Choose a drive with Up/Down + Enter, click, or press its letter:")
                    .font(theme::ui_font(12.5))
                    .color(pal.text_secondary),
            );
            ui.add_space(10.0);

            for (idx, drv) in drives.iter().enumerate() {
                let is_cur = idx == *cursor;
                let (rect, resp) = ui.allocate_exact_size(
                    Vec2::new(ui.available_width(), 48.0),
                    Sense::click(),
                );

                let (bg, border) = if is_cur {
                    (pal.cursor_active_bg, Stroke::new(1.5_f32, pal.active_ring))
                } else if resp.hovered() {
                    (pal.row_hover_bg, Stroke::new(1.0_f32, pal.border))
                } else {
                    (pal.surface_alt, Stroke::new(1.0_f32, pal.divider))
                };

                ui.painter().rect_filled(rect, Rounding::ZERO, bg);
                ui.painter().rect_stroke(rect, Rounding::ZERO, border);

                // Colorful drive letter badge pill
                let badge_colors = [
                    theme::GOOGLE_BLUE,
                    theme::GOOGLE_GREEN,
                    theme::GOOGLE_AMBER,
                    theme::GOOGLE_PURPLE,
                ];
                let badge_col = badge_colors[idx % badge_colors.len()];
                let badge = Rect::from_min_size(
                    Pos2::new(rect.left() + 10.0, rect.center().y - 14.0),
                    Vec2::new(38.0, 28.0),
                );
                ui.painter().rect_filled(badge, Rounding::ZERO, badge_col);
                ui.painter().text(
                    badge.center(),
                    Align2::CENTER_CENTER,
                    format!("{}:", drv.letter),
                    theme::mono_font(14.0),
                    egui::Color32::WHITE,
                );

                // Volume label & type
                let label_text = if drv.label.is_empty() {
                    format!("Local Disk ({})", drv.drive_type)
                } else {
                    format!("{} · {}", drv.label, drv.drive_type)
                };
                ui.painter().text(
                    Pos2::new(badge.right() + 12.0, rect.top() + 14.0),
                    Align2::LEFT_CENTER,
                    label_text,
                    theme::ui_font(theme::FONT_SIZE_MAIN),
                    if is_cur { pal.cursor_active_fg } else { pal.text_primary },
                );

                // Storage bar & space summary
                if let (Some(free), Some(total)) = (drv.free_bytes, drv.total_bytes) {
                    let used_frac = if total > 0 {
                        ((total.saturating_sub(free)) as f32 / total as f32).clamp(0.0, 1.0)
                    } else {
                        0.0
                    };
                    let bar = Rect::from_min_size(
                        Pos2::new(badge.right() + 12.0, rect.bottom() - 15.0),
                        Vec2::new(120.0, 6.0),
                    );
                    ui.painter()
                        .rect_filled(bar, Rounding::ZERO, pal.surface_chip);
                    ui.painter().rect_filled(
                        Rect::from_min_size(bar.min, Vec2::new((bar.width() * used_frac).max(4.0), 6.0)),
                        Rounding::ZERO,
                        if used_frac > 0.9 { theme::GOOGLE_RED } else { badge_col },
                    );

                    ui.painter().text(
                        Pos2::new(bar.right() + 10.0, rect.bottom() - 12.0),
                        Align2::LEFT_CENTER,
                        format!("{} free of {}", format_size_human(free), format_size_human(total)),
                        theme::ui_font(12.0),
                        pal.text_secondary,
                    );
                } else {
                    ui.painter().text(
                        Pos2::new(badge.right() + 12.0, rect.bottom() - 12.0),
                        Align2::LEFT_CENTER,
                        "Drive not ready",
                        theme::ui_font(12.0),
                        pal.text_muted,
                    );
                }

                if resp.clicked() {
                    *cursor = idx;
                    outcome = ModalOutcome::PickDrive {
                        side,
                        root: drv.root.clone(),
                    };
                }
                ui.add_space(6.0);
            }

            ui.add_space(4.0);
            if ui
                .add(
                    egui::Button::new(
                        RichText::new("Connect via SFTP... (Ctrl+K)")
                            .font(theme::ui_font(13.0))
                            .color(egui::Color32::WHITE),
                    )
                    .fill(theme::GOOGLE_GREEN)
                    .stroke(Stroke::NONE)
                    .rounding(Rounding::ZERO)
                    .min_size(Vec2::new(ui.available_width(), 30.0)),
                )
                .clicked()
            {
                outcome = ModalOutcome::RunAction(crate::action::Action::OpenSftpManager(side));
            }
        },
    );

    outcome
}
