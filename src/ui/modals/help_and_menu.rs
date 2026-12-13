use crate::action::Action;
use crate::state::modal::USER_MENU_ITEMS;
use crate::theme::{self, Palette};
use crate::ui::modals::ModalOutcome;
use crate::ui::{material_button, show_material_dialog, ButtonStyle};
use egui::{Align2, Context, Key, Pos2, Rect, RichText, Rounding, Sense, Stroke, Vec2};

pub fn show_help_modal(ctx: &Context, pal: &Palette) -> ModalOutcome {
    let mut outcome = ModalOutcome::None;

    if ctx.input(|i| i.key_pressed(Key::Escape) || i.key_pressed(Key::Enter) || i.key_pressed(Key::F1))
    {
        return ModalOutcome::Close;
    }

    show_material_dialog(
        ctx,
        "modal_help",
        "Vibrain Commander — Keyboard Shortcuts & Help",
        theme::GOOGLE_BLUE,
        pal,
        620.0,
        |ui| {
            struct HelpSection {
                title: &'static str,
                color: egui::Color32,
                rows: &'static [(&'static str, &'static str)],
            }
            let sections: &[HelpSection] = &[
                HelpSection {
                    title: "Function Keys",
                    color: theme::GOOGLE_BLUE,
                    rows: &[
                        ("F1", "Help & Keyboard Shortcuts"),
                        ("F2", "Quick Actions Menu (Terminal, Copy Path, Folder Size)"),
                        ("F3", "Built-in File Viewer (Text & Hex + Search)"),
                        ("F4 / Shift+F4", "Edit file / Create & Edit new file"),
                        ("F5", "Copy selected items to opposite panel"),
                        ("F6 / Shift+F6", "Move to opposite panel / Quick Rename in place"),
                        ("F7", "New Folder (supports nested paths like a/b/c)"),
                        ("F8 / Shift+F8", "Move to Recycle Bin / Permanent Delete"),
                        ("F10", "Quit Commander"),
                    ],
                },
                HelpSection {
                    title: "Navigation & Panels",
                    color: theme::GOOGLE_GREEN,
                    rows: &[
                        ("Tab", "Switch active panel (Left <-> Right)"),
                        ("Enter / Backspace", "Open folder or file / Go up to parent"),
                        ("Alt+F1 / Alt+F2", "Switch Drive for Left / Right panel"),
                        ("Ctrl+K", "Open SFTP Site Manager / Connect (FileZilla-style)"),
                        ("Ctrl+U / Alt+S", "Swap panels / Sync opposite panel"),
                        ("Ctrl+R / Ctrl+\\", "Refresh panel / Jump to drive root"),
                        ("Ctrl+F3..F7", "Sort by Name, Ext, Modified, Size, Unsorted"),
                        ("Ctrl+H", "Toggle Hidden & System files"),
                        ("/ or Ctrl+S", "Quick Filter current panel (Esc to clear)"),
                    ],
                },
                HelpSection {
                    title: "Selection & Command Bar",
                    color: theme::GOOGLE_AMBER,
                    rows: &[
                        ("Insert / Space", "Toggle select item & move cursor down"),
                        ("+ / - / *", "Select wildcard / Unselect wildcard / Invert"),
                        ("Ctrl+A", "Select all items in active panel"),
                        ("Ctrl+Enter", "Insert filename into command bar"),
                        ("Ctrl+Shift+C", "Copy full path to clipboard"),
                    ],
                },
            ];

            egui::ScrollArea::vertical().max_height(420.0).show(ui, |ui| {
                for sec in sections {
                    ui.label(
                        RichText::new(sec.title)
                            .font(theme::ui_font(14.0))
                            .color(sec.color)
                            .strong(),
                    );
                    ui.add_space(4.0);
                    for (key, desc) in sec.rows {
                        ui.horizontal(|ui| {
                            egui::Frame::none()
                                .fill(pal.surface_chip)
                                .rounding(Rounding::ZERO)
                                .stroke(Stroke::new(1.0_f32, pal.border))
                                .inner_margin(egui::Margin::symmetric(8.0, 2.0))
                                .show(ui, |ui| {
                                    ui.set_min_width(126.0);
                                    ui.label(
                                        RichText::new(*key)
                                            .font(theme::mono_font(12.0))
                                            .color(pal.text_primary),
                                    );
                                });
                            ui.add_space(6.0);
                            ui.label(
                                RichText::new(*desc)
                                    .font(theme::ui_font(13.0))
                                    .color(pal.text_secondary),
                            );
                        });
                    }
                    ui.add_space(10.0);
                }
            });

            ui.add_space(10.0);
            ui.horizontal(|ui| {
                if material_button(ui, "Close (Esc)", ButtonStyle::Primary, false, pal).clicked() {
                    outcome = ModalOutcome::Close;
                }
            });
        },
    );

    outcome
}

pub fn show_about_modal(
    ctx: &Context,
    logo: Option<&egui::TextureHandle>,
    pal: &Palette,
) -> ModalOutcome {
    let mut outcome = ModalOutcome::None;
    const REPO_URL: &str = "https://github.com/vibrainstudioofficial/vibrain-commander";

    if ctx.input(|i| i.key_pressed(Key::Escape) || i.key_pressed(Key::Enter)) {
        return ModalOutcome::Close;
    }

    show_material_dialog(
        ctx,
        "modal_about",
        "About Vibrain Commander",
        theme::GOOGLE_GREEN,
        pal,
        490.0,
        |ui| {
            ui.horizontal(|ui| {
                if let Some(tex) = logo {
                    egui::Frame::none()
                        .fill(pal.surface_alt)
                        .stroke(Stroke::new(1.0_f32, pal.border))
                        .rounding(Rounding::ZERO)
                        .inner_margin(egui::Margin::same(6.0))
                        .show(ui, |ui| {
                            ui.add(egui::Image::new(tex).fit_to_exact_size(Vec2::splat(68.0)));
                        });
                    ui.add_space(12.0);
                }

                ui.vertical(|ui| {
                    ui.horizontal(|ui| {
                        ui.label(
                            RichText::new("Vibrain Commander")
                                .font(theme::ui_font(18.0))
                                .color(pal.text_primary)
                                .strong(),
                        );
                        egui::Frame::none()
                            .fill(theme::GOOGLE_GREEN)
                            .rounding(Rounding::ZERO)
                            .inner_margin(egui::Margin::symmetric(6.0, 1.0))
                            .show(ui, |ui| {
                                ui.label(
                                    RichText::new(concat!("v", env!("CARGO_PKG_VERSION")))
                                        .font(theme::mono_font(11.5))
                                        .color(egui::Color32::WHITE)
                                        .strong(),
                                );
                            });
                    });
                    ui.add_space(4.0);
                    ui.label(
                        RichText::new(
                            "Fast, keyboard-first dual-pane file explorer & SFTP client inspired by Norton Commander and FileZilla.",
                        )
                        .font(theme::ui_font(13.0))
                        .color(pal.text_secondary),
                    );
                });
            });

            ui.add_space(12.0);
            egui::Frame::none()
                .fill(pal.surface_alt)
                .stroke(Stroke::new(1.0_f32, pal.border))
                .rounding(Rounding::ZERO)
                .inner_margin(egui::Margin::symmetric(12.0, 10.0))
                .show(ui, |ui| {
                    let meta_rows = [
                        ("Author", "Vibrain"),
                        ("License", "MIT License (Open Source)"),
                        ("Tech Stack", "100% Rust · egui / eframe · russh / russh-sftp"),
                        ("GitHub", REPO_URL),
                    ];
                    for (k, v) in meta_rows {
                        ui.horizontal(|ui| {
                            ui.label(
                                RichText::new(format!("{:<12}", k))
                                    .font(theme::mono_font(12.0))
                                    .color(pal.text_muted),
                            );
                            ui.label(
                                RichText::new(v)
                                    .font(theme::ui_font(12.5))
                                    .color(pal.text_primary),
                            );
                        });
                    }
                });

            ui.add_space(14.0);
            ui.horizontal(|ui| {
                if material_button(ui, "Check Updates", ButtonStyle::Tonal, false, pal).clicked() {
                    outcome = ModalOutcome::RunAction(Action::CheckForUpdates { silent: false });
                }
                if material_button(ui, "Open GitHub", ButtonStyle::Tonal, false, pal).clicked() {
                    let _ = open::that_detached(REPO_URL);
                }
                if material_button(ui, "Close (Esc)", ButtonStyle::Primary, false, pal).clicked() {
                    outcome = ModalOutcome::Close;
                }
            });
        },
    );

    outcome
}

pub fn show_user_menu_modal(
    ctx: &Context,
    cursor: &mut usize,
    pal: &Palette,
) -> ModalOutcome {
    let mut outcome = ModalOutcome::None;

    if ctx.input(|i| i.key_pressed(Key::Escape) || i.key_pressed(Key::F2)) {
        return ModalOutcome::Close;
    }

    ctx.input(|i| {
        if i.key_pressed(Key::ArrowUp) && *cursor > 0 {
            *cursor -= 1;
        }
        if i.key_pressed(Key::ArrowDown) && *cursor + 1 < USER_MENU_ITEMS.len() {
            *cursor += 1;
        }
        if i.key_pressed(Key::Enter) {
            outcome = user_menu_action(*cursor);
        }
        for ev in &i.events {
            if let egui::Event::Text(txt) = ev {
                if let Some(ch) = txt.chars().next() {
                    if let Some(idx) = USER_MENU_ITEMS.iter().position(|item| item.hotkey == ch) {
                        outcome = user_menu_action(idx);
                    }
                }
            }
        }
    });

    if !matches!(outcome, ModalOutcome::None) {
        return outcome;
    }

    show_material_dialog(
        ctx,
        "modal_user_menu",
        "Quick Actions (F2)",
        theme::GOOGLE_GREEN,
        pal,
        500.0,
        |ui| {
            let dot_colors = [
                theme::GOOGLE_BLUE,
                theme::GOOGLE_GREEN,
                theme::GOOGLE_AMBER,
                theme::GOOGLE_PURPLE,
                theme::GOOGLE_TEAL,
                theme::GOOGLE_BLUE_LIGHT,
                theme::GOOGLE_RED,
            ];

            for (idx, item) in USER_MENU_ITEMS.iter().enumerate() {
                let is_cur = idx == *cursor;
                let (rect, resp) = ui.allocate_exact_size(
                    Vec2::new(ui.available_width(), 38.0),
                    Sense::click(),
                );
                let (bg, border) = if is_cur {
                    (pal.cursor_active_bg, Stroke::new(1.5_f32, pal.active_ring))
                } else if resp.hovered() {
                    (pal.row_hover_bg, Stroke::new(1.0_f32, pal.border))
                } else {
                    (pal.surface_alt, Stroke::NONE)
                };
                ui.painter().rect_filled(rect, Rounding::ZERO, bg);
                ui.painter().rect_stroke(rect, Rounding::ZERO, border);

                let badge = Rect::from_min_size(
                    Pos2::new(rect.left() + 8.0, rect.center().y - 11.0),
                    Vec2::new(22.0, 22.0),
                );
                ui.painter()
                    .rect_filled(badge, Rounding::ZERO, dot_colors[idx % dot_colors.len()]);
                ui.painter().text(
                    badge.center(),
                    Align2::CENTER_CENTER,
                    item.hotkey.to_string(),
                    theme::mono_font(12.5),
                    egui::Color32::WHITE,
                );

                ui.painter().text(
                    Pos2::new(badge.right() + 10.0, rect.top() + 12.0),
                    Align2::LEFT_CENTER,
                    item.label,
                    theme::ui_font(13.5),
                    if is_cur { pal.cursor_active_fg } else { pal.text_primary },
                );
                ui.painter().text(
                    Pos2::new(badge.right() + 10.0, rect.bottom() - 10.0),
                    Align2::LEFT_CENTER,
                    item.description,
                    theme::ui_font(11.5),
                    pal.text_secondary,
                );

                if resp.clicked() {
                    *cursor = idx;
                    outcome = user_menu_action(idx);
                }
                ui.add_space(4.0);
            }
        },
    );

    outcome
}

fn user_menu_action(index: usize) -> ModalOutcome {
    match index {
        0 => ModalOutcome::RunAction(Action::OpenTerminalHere),
        1 => ModalOutcome::RunAction(Action::CopyPathToClipboard),
        2 => ModalOutcome::RunAction(Action::OpenNewFileDialog),
        3 => ModalOutcome::RunAction(Action::CalcCurrentDirSize),
        4 => ModalOutcome::RunAction(Action::SwapPanels),
        5 => ModalOutcome::RunAction(Action::SyncOtherPane),
        6 => ModalOutcome::RunAction(Action::ToggleHidden),
        7 => ModalOutcome::RunAction(Action::OpenSftpManager(crate::action::PaneSide::Right)),
        _ => ModalOutcome::Close,
    }
}
