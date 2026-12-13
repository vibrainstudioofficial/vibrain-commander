use crate::theme::{self, Palette};
use crate::ui::modals::ModalOutcome;
use crate::ui::{material_button, show_material_dialog, ButtonStyle};
use egui::{Context, Key, RichText, Rounding, Stroke, TextEdit};
use std::path::{Path, PathBuf};

fn material_text_input(
    ui: &mut egui::Ui,
    id: &str,
    text: &mut String,
    hint: &str,
    needs_focus: &mut bool,
    pal: &Palette,
) -> egui::Response {
    let mut inner_resp = None;
    egui::Frame::none()
        .fill(pal.surface_alt)
        .rounding(Rounding::ZERO)
        .stroke(Stroke::new(1.5_f32, pal.active_ring))
        .inner_margin(egui::Margin::symmetric(10.0, 7.0))
        .show(ui, |ui| {
            let resp = ui.add(
                TextEdit::singleline(text)
                    .id_salt(id)
                    .font(theme::mono_font(theme::FONT_SIZE_MAIN))
                    .text_color(pal.text_primary)
                    .hint_text(hint)
                    .frame(false)
                    .desired_width(ui.available_width()),
            );
            if *needs_focus {
                resp.request_focus();
                *needs_focus = false;
            }
            inner_resp = Some(resp);
        });
    inner_resp.unwrap()
}

pub fn show_mkdir_modal(
    ctx: &Context,
    input: &mut String,
    needs_focus: &mut bool,
    pal: &Palette,
) -> ModalOutcome {
    let mut outcome = ModalOutcome::None;
    if ctx.input(|i| i.key_pressed(Key::Escape)) {
        return ModalOutcome::Close;
    }

    show_material_dialog(
        ctx,
        "modal_mkdir",
        "New Folder (F7)",
        theme::GOOGLE_GREEN,
        pal,
        460.0,
        |ui| {
            ui.label(
                RichText::new("Enter folder name (supports nested paths like a/b/c):")
                    .color(pal.text_secondary),
            );
            ui.add_space(8.0);
            let resp = material_text_input(ui, "mkdir_input", input, "my-folder", needs_focus, pal);
            let enter = (resp.lost_focus() || resp.has_focus())
                && ui.input(|i| i.key_pressed(Key::Enter));

            ui.add_space(14.0);
            ui.horizontal(|ui| {
                if material_button(ui, "Create", ButtonStyle::Primary, false, pal).clicked() || enter {
                    outcome = ModalOutcome::ConfirmMkDir(input.clone());
                }
                if material_button(ui, "Cancel", ButtonStyle::Tonal, false, pal).clicked() {
                    outcome = ModalOutcome::Close;
                }
            });
        },
    );

    outcome
}

pub fn show_new_file_modal(
    ctx: &Context,
    input: &mut String,
    needs_focus: &mut bool,
    pal: &Palette,
) -> ModalOutcome {
    let mut outcome = ModalOutcome::None;
    if ctx.input(|i| i.key_pressed(Key::Escape)) {
        return ModalOutcome::Close;
    }

    show_material_dialog(
        ctx,
        "modal_newfile",
        "Create & Edit New File (Shift+F4)",
        theme::GOOGLE_BLUE,
        pal,
        460.0,
        |ui| {
            ui.label(RichText::new("Enter new filename:").color(pal.text_secondary));
            ui.add_space(8.0);
            let resp = material_text_input(ui, "newfile_input", input, "notes.txt", needs_focus, pal);
            let enter = (resp.lost_focus() || resp.has_focus())
                && ui.input(|i| i.key_pressed(Key::Enter));

            ui.add_space(14.0);
            ui.horizontal(|ui| {
                if material_button(ui, "Create & Edit", ButtonStyle::Primary, false, pal).clicked()
                    || enter
                {
                    outcome = ModalOutcome::ConfirmNewFile(input.clone());
                }
                if material_button(ui, "Cancel", ButtonStyle::Tonal, false, pal).clicked() {
                    outcome = ModalOutcome::Close;
                }
            });
        },
    );

    outcome
}

pub fn show_transfer_modal(
    ctx: &Context,
    is_move: bool,
    sources: &[PathBuf],
    dest_input: &mut String,
    needs_focus: &mut bool,
    pal: &Palette,
) -> ModalOutcome {
    let mut outcome = ModalOutcome::None;
    if ctx.input(|i| i.key_pressed(Key::Escape)) {
        return ModalOutcome::Close;
    }

    let title = if is_move {
        "Move / Rename (F6)"
    } else {
        "Copy Items (F5)"
    };
    let verb = if is_move { "Move" } else { "Copy" };
    let accent = if is_move {
        theme::GOOGLE_AMBER
    } else {
        theme::GOOGLE_BLUE
    };

    let summary = if sources.len() == 1 {
        let name = sources[0]
            .file_name()
            .map(|s| s.to_string_lossy().into_owned())
            .unwrap_or_else(|| sources[0].display().to_string());
        format!("{} \"{}\" to:", verb, name)
    } else {
        format!("{} {} selected item(s) to:", verb, sources.len())
    };

    show_material_dialog(
        ctx,
        if is_move { "modal_move" } else { "modal_copy" },
        title,
        accent,
        pal,
        520.0,
        |ui| {
            ui.label(RichText::new(summary).color(pal.text_secondary));
            ui.add_space(8.0);
            let resp =
                material_text_input(ui, "transfer_dest", dest_input, "Destination path", needs_focus, pal);
            let enter = (resp.lost_focus() || resp.has_focus())
                && ui.input(|i| i.key_pressed(Key::Enter));

            ui.add_space(14.0);
            ui.horizontal(|ui| {
                if material_button(ui, verb, ButtonStyle::Primary, false, pal).clicked() || enter {
                    outcome = if is_move {
                        ModalOutcome::ConfirmMove {
                            sources: sources.to_vec(),
                            dest: dest_input.clone(),
                        }
                    } else {
                        ModalOutcome::ConfirmCopy {
                            sources: sources.to_vec(),
                            dest: dest_input.clone(),
                        }
                    };
                }
                if material_button(ui, "Cancel", ButtonStyle::Tonal, false, pal).clicked() {
                    outcome = ModalOutcome::Close;
                }
            });
        },
    );

    outcome
}

pub fn show_rename_modal(
    ctx: &Context,
    source: &Path,
    new_name: &mut String,
    needs_focus: &mut bool,
    pal: &Palette,
) -> ModalOutcome {
    let mut outcome = ModalOutcome::None;
    if ctx.input(|i| i.key_pressed(Key::Escape)) {
        return ModalOutcome::Close;
    }

    let old_name = source
        .file_name()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_default();

    show_material_dialog(
        ctx,
        "modal_rename",
        "Quick Rename (Shift+F6)",
        theme::GOOGLE_BLUE,
        pal,
        460.0,
        |ui| {
            ui.label(
                RichText::new(format!("Rename \"{}\" to:", old_name)).color(pal.text_secondary),
            );
            ui.add_space(8.0);
            let resp = material_text_input(ui, "rename_input", new_name, "New name", needs_focus, pal);
            let enter = (resp.lost_focus() || resp.has_focus())
                && ui.input(|i| i.key_pressed(Key::Enter));

            ui.add_space(14.0);
            ui.horizontal(|ui| {
                if material_button(ui, "Rename", ButtonStyle::Primary, false, pal).clicked() || enter {
                    outcome = ModalOutcome::ConfirmRename {
                        source: source.to_path_buf(),
                        new_name: new_name.clone(),
                    };
                }
                if material_button(ui, "Cancel", ButtonStyle::Tonal, false, pal).clicked() {
                    outcome = ModalOutcome::Close;
                }
            });
        },
    );

    outcome
}

pub fn show_delete_modal(
    ctx: &Context,
    targets: &[PathBuf],
    permanent: bool,
    focus_delete: &mut bool,
    pal: &Palette,
) -> ModalOutcome {
    let mut outcome = ModalOutcome::None;
    if ctx.input(|i| i.key_pressed(Key::Escape)) {
        return ModalOutcome::Close;
    }
    if ctx.input(|i| {
        i.key_pressed(Key::Tab) || i.key_pressed(Key::ArrowLeft) || i.key_pressed(Key::ArrowRight)
    }) {
        *focus_delete = !*focus_delete;
    }
    if ctx.input(|i| i.key_pressed(Key::Enter)) {
        return if *focus_delete {
            ModalOutcome::ConfirmDelete {
                targets: targets.to_vec(),
                permanent,
            }
        } else {
            ModalOutcome::Close
        };
    }

    let title = if permanent {
        "Delete Permanently? (Shift+F8)"
    } else {
        "Move to Recycle Bin? (F8)"
    };

    let msg = if targets.len() == 1 {
        let name = targets[0]
            .file_name()
            .map(|s| s.to_string_lossy().into_owned())
            .unwrap_or_else(|| targets[0].display().to_string());
        if permanent {
            format!("Permanently delete \"{}\"? This action cannot be undone.", name)
        } else {
            format!("Move \"{}\" to Windows Recycle Bin?", name)
        }
    } else if permanent {
        format!(
            "Permanently delete {} selected item(s)? This action cannot be undone.",
            targets.len()
        )
    } else {
        format!("Move {} selected item(s) to Windows Recycle Bin?", targets.len())
    };

    show_material_dialog(
        ctx,
        "modal_delete",
        title,
        theme::GOOGLE_RED,
        pal,
        480.0,
        |ui| {
            if permanent {
                egui::Frame::none()
                    .fill(pal.danger_tint)
                    .rounding(Rounding::ZERO)
                    .stroke(Stroke::new(1.0_f32, theme::GOOGLE_RED))
                    .inner_margin(egui::Margin::symmetric(10.0, 8.0))
                    .show(ui, |ui| {
                        ui.label(RichText::new(msg).color(theme::GOOGLE_RED).strong());
                    });
            } else {
                ui.label(RichText::new(msg).color(pal.text_secondary));
            }

            ui.add_space(14.0);
            ui.horizontal(|ui| {
                let del_label = if permanent { "Delete Forever" } else { "Move to Bin" };
                if material_button(ui, del_label, ButtonStyle::Danger, *focus_delete, pal).clicked()
                {
                    outcome = ModalOutcome::ConfirmDelete {
                        targets: targets.to_vec(),
                        permanent,
                    };
                }
                if material_button(ui, "Cancel", ButtonStyle::Tonal, !*focus_delete, pal).clicked()
                {
                    outcome = ModalOutcome::Close;
                }
            });
        },
    );

    outcome
}

pub fn show_select_pattern_modal(
    ctx: &Context,
    add: bool,
    pattern: &mut String,
    needs_focus: &mut bool,
    pal: &Palette,
) -> ModalOutcome {
    let mut outcome = ModalOutcome::None;
    if ctx.input(|i| i.key_pressed(Key::Escape)) {
        return ModalOutcome::Close;
    }

    let title = if add {
        "Select by Wildcard (+)"
    } else {
        "Unselect by Wildcard (-)"
    };

    show_material_dialog(
        ctx,
        "modal_pattern",
        title,
        theme::GOOGLE_YELLOW,
        pal,
        420.0,
        |ui| {
            ui.label(
                RichText::new("Enter wildcard pattern (e.g. *, *.rs, *.png, report_*):")
                    .color(pal.text_secondary),
            );
            ui.add_space(8.0);
            let resp = material_text_input(ui, "pattern_input", pattern, "*.*", needs_focus, pal);
            let enter = (resp.lost_focus() || resp.has_focus())
                && ui.input(|i| i.key_pressed(Key::Enter));

            ui.add_space(14.0);
            ui.horizontal(|ui| {
                if material_button(ui, "Apply", ButtonStyle::Primary, false, pal).clicked() || enter {
                    outcome = ModalOutcome::ConfirmSelectPattern {
                        add,
                        pattern: pattern.clone(),
                    };
                }
                if material_button(ui, "Cancel", ButtonStyle::Tonal, false, pal).clicked() {
                    outcome = ModalOutcome::Close;
                }
            });
        },
    );

    outcome
}

pub fn show_alert_modal(
    ctx: &Context,
    title: &str,
    message: &str,
    is_error: bool,
    pal: &Palette,
) -> ModalOutcome {
    let mut outcome = ModalOutcome::None;
    if ctx.input(|i| i.key_pressed(Key::Escape) || i.key_pressed(Key::Enter)) {
        return ModalOutcome::Close;
    }

    let accent = if is_error {
        theme::GOOGLE_RED
    } else {
        theme::GOOGLE_BLUE
    };

    show_material_dialog(ctx, "modal_alert", title, accent, pal, 480.0, |ui| {
        ui.label(RichText::new(message).color(pal.text_secondary));
        ui.add_space(14.0);
        ui.horizontal(|ui| {
            if material_button(
                ui,
                "OK",
                if is_error { ButtonStyle::Danger } else { ButtonStyle::Primary },
                false,
                pal,
            )
            .clicked()
            {
                outcome = ModalOutcome::Close;
            }
        });
    });

    outcome
}

pub fn show_quit_modal(ctx: &Context, focus_yes: &mut bool, pal: &Palette) -> ModalOutcome {
    let mut outcome = ModalOutcome::None;

    if ctx.input(|i| i.key_pressed(Key::Escape) || i.key_pressed(Key::N)) {
        return ModalOutcome::Close;
    }
    if ctx.input(|i| i.key_pressed(Key::Y)) {
        return ModalOutcome::ConfirmQuit;
    }
    if ctx.input(|i| i.key_pressed(Key::ArrowLeft)) {
        *focus_yes = true;
    } else if ctx.input(|i| i.key_pressed(Key::ArrowRight)) {
        *focus_yes = false;
    } else if ctx.input(|i| i.key_pressed(Key::Tab)) {
        *focus_yes = !*focus_yes;
    }
    if ctx.input(|i| i.key_pressed(Key::Enter)) {
        return if *focus_yes {
            ModalOutcome::ConfirmQuit
        } else {
            ModalOutcome::Close
        };
    }

    show_material_dialog(
        ctx,
        "modal_quit",
        "Quit Vibrain Commander",
        theme::GOOGLE_RED,
        pal,
        390.0,
        |ui| {
            ui.label(
                RichText::new("Are you sure you want to close Vibrain Commander?")
                    .color(pal.text_secondary),
            );
            ui.add_space(16.0);
            ui.horizontal(|ui| {
                if material_button(ui, "Quit (Y)", ButtonStyle::Danger, *focus_yes, pal).clicked() {
                    outcome = ModalOutcome::ConfirmQuit;
                }
                if material_button(ui, "Cancel (N)", ButtonStyle::Tonal, !*focus_yes, pal).clicked()
                {
                    outcome = ModalOutcome::Close;
                }
            });
        },
    );

    outcome
}
