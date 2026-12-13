use crate::fs::entry::format_size_human;
use crate::theme::{self, Palette};
use crate::ui::modals::ModalOutcome;
use crate::ui::{material_button, show_material_dialog, ButtonStyle};
use crate::updater::{is_portable_install, ReleaseInfo, CURRENT_VERSION};
use egui::{Context, Key, Rect, RichText, Rounding, Stroke, Vec2};

pub fn show_update_checking_modal(ctx: &Context, pal: &Palette) -> ModalOutcome {
    let mut outcome = ModalOutcome::None;
    if ctx.input(|i| i.key_pressed(Key::Escape)) {
        return ModalOutcome::Close;
    }

    show_material_dialog(
        ctx,
        "modal_update_checking",
        "Checking for Updates...",
        theme::GOOGLE_BLUE,
        pal,
        400.0,
        |ui| {
            ui.label(
                RichText::new("Contacting commander.vibrain.id for the latest release...")
                    .color(pal.text_secondary),
            );
            ui.add_space(12.0);
            ui.horizontal(|ui| {
                if material_button(ui, "Cancel", ButtonStyle::Tonal, false, pal).clicked() {
                    outcome = ModalOutcome::Close;
                }
            });
        },
    );

    outcome
}

pub fn show_update_prompt_modal(
    ctx: &Context,
    release: &ReleaseInfo,
    pal: &Palette,
) -> ModalOutcome {
    let mut outcome = ModalOutcome::None;
    if ctx.input(|i| i.key_pressed(Key::Escape)) {
        return ModalOutcome::Close;
    }

    let portable = is_portable_install();
    let mode_label = if portable {
        "Portable Silent Update (keeps config.toml)"
    } else {
        "Silent Installer (/VERYSILENT + auto-relaunch)"
    };
    let pkg_size = if portable && release.portable_size > 0 {
        release.portable_size
    } else {
        release.setup_size
    };

    show_material_dialog(
        ctx,
        "modal_update_available",
        "Update Available",
        theme::GOOGLE_GREEN,
        pal,
        480.0,
        |ui| {
            ui.label(
                RichText::new("A newer version of Vibrain Commander is ready to install.")
                    .color(pal.text_primary),
            );
            ui.add_space(10.0);

            egui::Frame::none()
                .fill(pal.surface_alt)
                .stroke(Stroke::new(1.0_f32, pal.border))
                .rounding(Rounding::ZERO)
                .inner_margin(egui::Margin::symmetric(12.0, 10.0))
                .show(ui, |ui| {
                    let size_txt = if pkg_size > 0 {
                        format_size_human(pkg_size)
                    } else {
                        "Unknown".to_string()
                    };
                    let latest_txt = if release.published_at.is_empty() {
                        release.version.clone()
                    } else {
                        format!("{} ({})", release.version, release.published_at)
                    };
                    let rows = [
                        ("Current", format!("v{}", CURRENT_VERSION)),
                        ("Latest", latest_txt),
                        ("Package", size_txt),
                        ("Method", mode_label.to_string()),
                    ];
                    for (k, v) in rows {
                        ui.horizontal(|ui| {
                            ui.label(
                                RichText::new(format!("{:<10}", k))
                                    .font(theme::mono_font(12.0))
                                    .color(pal.text_muted),
                            );
                            ui.label(
                                RichText::new(v)
                                    .font(theme::ui_font(13.0))
                                    .color(pal.text_primary),
                            );
                        });
                    }
                });

            ui.add_space(14.0);
            ui.horizontal(|ui| {
                if material_button(
                    ui,
                    "Update Silently Now",
                    ButtonStyle::Primary,
                    false,
                    pal,
                )
                .clicked()
                {
                    outcome = ModalOutcome::StartSilentUpdate(release.clone());
                }
                if !release.html_url.is_empty()
                    && material_button(ui, "Release Notes", ButtonStyle::Tonal, false, pal)
                        .clicked()
                {
                    let _ = open::that_detached(&release.html_url);
                }
                if material_button(ui, "Later", ButtonStyle::Outlined, false, pal).clicked() {
                    outcome = ModalOutcome::Close;
                }
            });
        },
    );

    outcome
}

pub fn show_updating_modal(
    ctx: &Context,
    version: &str,
    downloaded: u64,
    total: u64,
    installing: bool,
    pal: &Palette,
) -> ModalOutcome {
    let mut outcome = ModalOutcome::None;

    if !installing && ctx.input(|i| i.key_pressed(Key::Escape)) {
        return ModalOutcome::CancelSilentUpdate;
    }

    show_material_dialog(
        ctx,
        "modal_updating",
        &format!("Updating to {}...", version),
        theme::GOOGLE_GREEN,
        pal,
        460.0,
        |ui| {
            let status_txt = if installing {
                "Installing silently and restarting Vibrain Commander..."
            } else {
                "Downloading update package..."
            };
            ui.label(RichText::new(status_txt).color(pal.text_secondary));
            ui.add_space(10.0);

            let frac = if installing {
                1.0
            } else if total > 0 {
                (downloaded as f32 / total as f32).clamp(0.0, 1.0)
            } else {
                0.0
            };

            let bar_w = ui.available_width();
            let (bar_rect, _) =
                ui.allocate_exact_size(Vec2::new(bar_w, 12.0), egui::Sense::hover());
            ui.painter()
                .rect_filled(bar_rect, Rounding::ZERO, pal.surface_chip);
            let fill_rect = Rect::from_min_size(
                bar_rect.min,
                Vec2::new((bar_rect.width() * frac).max(6.0 * frac), bar_rect.height()),
            );
            ui.painter()
                .rect_filled(fill_rect, Rounding::ZERO, theme::GOOGLE_GREEN);

            ui.add_space(8.0);
            if !installing {
                let stats = if total > 0 {
                    format!(
                        "{} / {} ({}%)",
                        format_size_human(downloaded),
                        format_size_human(total),
                        (frac * 100.0) as u32
                    )
                } else {
                    format!("Downloaded {}", format_size_human(downloaded))
                };
                ui.label(
                    RichText::new(stats)
                        .font(theme::mono_font(12.5))
                        .color(pal.text_primary),
                );
                ui.add_space(12.0);
                ui.horizontal(|ui| {
                    if material_button(ui, "Cancel (Esc)", ButtonStyle::Tonal, false, pal).clicked()
                    {
                        outcome = ModalOutcome::CancelSilentUpdate;
                    }
                });
            }
        },
    );

    outcome
}
