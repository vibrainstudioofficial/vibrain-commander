use crate::action::{Action, PaneSide};
use crate::config::AppConfig;
use crate::fs::listing::SortKey;
use crate::theme::{self, Palette};
use egui::{Context, RichText, Rounding, Sense, Stroke, TopBottomPanel, Vec2};

#[allow(clippy::too_many_arguments)]
pub fn show_menu_bar(
    ctx: &Context,
    config: &mut AppConfig,
    active_side: PaneSide,
    any_sftp_connected: bool,
    available_update_ver: Option<&str>,
    logo: Option<&egui::TextureHandle>,
    pal: &Palette,
    actions: &mut Vec<Action>,
) {
    TopBottomPanel::top("google_appbar")
        .exact_height(40.0)
        .frame(
            egui::Frame::none()
                .fill(pal.canvas_bg)
                .inner_margin(egui::Margin::symmetric(10.0, 5.0)),
        )
        .show(ctx, |ui| {
            ui.horizontal_centered(|ui| {
                // Vibrain Commander Logo only (clickable to open About)
                if let Some(tex) = logo {
                    let (logo_rect, resp) = ui.allocate_exact_size(Vec2::splat(26.0), Sense::click());
                    if resp.hovered() {
                        ui.painter()
                            .rect_filled(logo_rect, Rounding::ZERO, pal.surface_chip);
                    }
                    egui::Image::new(tex).paint_at(ui, logo_rect.shrink(1.0));
                    if resp.on_hover_text("About Vibrain Commander").clicked() {
                        actions.push(Action::OpenAbout);
                    }
                }

                ui.add_space(6.0);

                // Clean dropdown menus
                ui.scope(|ui| {
                    let style = ui.style_mut();
                    style.visuals.widgets.inactive.weak_bg_fill = egui::Color32::TRANSPARENT;
                    style.visuals.widgets.inactive.bg_fill = egui::Color32::TRANSPARENT;
                    style.visuals.widgets.inactive.fg_stroke.color = pal.text_secondary;
                    style.visuals.widgets.hovered.weak_bg_fill = pal.surface_chip;
                    style.visuals.widgets.hovered.fg_stroke.color = pal.text_primary;
                    style.visuals.widgets.open.weak_bg_fill = pal.cursor_active_bg;
                    style.visuals.widgets.open.fg_stroke.color = pal.cursor_active_fg;

                    pane_menu(ui, "Left", PaneSide::Left, pal, actions);

                    ui.menu_button(menu_text("Files", pal), |ui| {
                        if ui.button("View                     F3").clicked() {
                            actions.push(Action::ViewCurrentFile);
                            ui.close_menu();
                        }
                        if ui.button("Edit                     F4").clicked() {
                            actions.push(Action::EditCurrentFile);
                            ui.close_menu();
                        }
                        if ui.button("New File           Shift+F4").clicked() {
                            actions.push(Action::OpenNewFileDialog);
                            ui.close_menu();
                        }
                        ui.separator();
                        if ui.button("Copy                     F5").clicked() {
                            actions.push(Action::OpenCopyDialog);
                            ui.close_menu();
                        }
                        if ui.button("Move / Rename            F6").clicked() {
                            actions.push(Action::OpenMoveDialog);
                            ui.close_menu();
                        }
                        if ui.button("Quick Rename       Shift+F6").clicked() {
                            actions.push(Action::OpenQuickRenameDialog);
                            ui.close_menu();
                        }
                        if ui.button("New Folder               F7").clicked() {
                            actions.push(Action::OpenMkDirDialog);
                            ui.close_menu();
                        }
                        ui.separator();
                        if ui.button("Move to Recycle Bin      F8").clicked() {
                            actions.push(Action::OpenDeleteDialog { permanent: false });
                            ui.close_menu();
                        }
                        if ui.button("Permanent Delete   Shift+F8").clicked() {
                            actions.push(Action::OpenDeleteDialog { permanent: true });
                            ui.close_menu();
                        }
                        ui.separator();
                        if ui.button("Select by Pattern         +").clicked() {
                            actions.push(Action::OpenSelectPattern { add: true });
                            ui.close_menu();
                        }
                        if ui.button("Unselect by Pattern       -").clicked() {
                            actions.push(Action::OpenSelectPattern { add: false });
                            ui.close_menu();
                        }
                        if ui.button("Invert Selection          *").clicked() {
                            actions.push(Action::InvertSelection);
                            ui.close_menu();
                        }
                        if ui.button("Select All           Ctrl+A").clicked() {
                            actions.push(Action::SelectAll);
                            ui.close_menu();
                        }
                        ui.separator();
                        if ui.button("Quit                    F10").clicked() {
                            actions.push(Action::RequestQuit);
                            ui.close_menu();
                        }
                    });

                    ui.menu_button(menu_text("Commands", pal), |ui| {
                        if ui.button("SFTP Site Manager    Ctrl+K").clicked() {
                            actions.push(Action::OpenSftpManager(active_side));
                            ui.close_menu();
                        }
                        if ui.button("Quick Actions            F2").clicked() {
                            actions.push(Action::OpenUserMenu);
                            ui.close_menu();
                        }
                        if ui.button("Swap Panels          Ctrl+U").clicked() {
                            actions.push(Action::SwapPanels);
                            ui.close_menu();
                        }
                        if ui.button("Sync Opposite         Alt+S").clicked() {
                            actions.push(Action::SyncOtherPane);
                            ui.close_menu();
                        }
                        if ui.button("Quick Filter              /").clicked() {
                            actions.push(Action::StartQuickFilter);
                            ui.close_menu();
                        }
                        ui.separator();
                        if ui.button("Calculate Folder Size").clicked() {
                            actions.push(Action::CalcCurrentDirSize);
                            ui.close_menu();
                        }
                        if ui.button("Open Terminal Here").clicked() {
                            actions.push(Action::OpenTerminalHere);
                            ui.close_menu();
                        }
                        if ui.button("Copy Full Path   Ctrl+Sh+C").clicked() {
                            actions.push(Action::CopyPathToClipboard);
                            ui.close_menu();
                        }
                    });

                    ui.menu_button(menu_text("Options", pal), |ui| {
                        let hidden_txt = if config.show_hidden {
                            "[x] Show Hidden & System (Ctrl+H)"
                        } else {
                            "[ ] Show Hidden & System (Ctrl+H)"
                        };
                        if ui.button(hidden_txt).clicked() {
                            actions.push(Action::ToggleHidden);
                            ui.close_menu();
                        }

                        let human_txt = if config.human_readable_sizes {
                            "[x] Human-Readable Sizes (KB/MB/GB)"
                        } else {
                            "[ ] Human-Readable Sizes (KB/MB/GB)"
                        };
                        if ui.button(human_txt).clicked() {
                            actions.push(Action::ToggleHumanSizes);
                            ui.close_menu();
                        }

                        let theme_txt = if config.classic_mode {
                            "[x] Classic Theme (Norton Commander)"
                        } else {
                            "[ ] Classic Theme (Norton Commander)"
                        };
                        if ui.button(theme_txt).clicked() {
                            actions.push(Action::ToggleTheme);
                            ui.close_menu();
                        }

                        let quit_txt = if config.confirm_quit {
                            "[x] Confirm Before Quit"
                        } else {
                            "[ ] Confirm Before Quit"
                        };
                        if ui.button(quit_txt).clicked() {
                            config.confirm_quit = !config.confirm_quit;
                            config.save();
                            ui.close_menu();
                        }

                        let auto_upd_txt = if config.auto_check_updates {
                            "[x] Auto-Check Updates on Startup"
                        } else {
                            "[ ] Auto-Check Updates on Startup"
                        };
                        if ui.button(auto_upd_txt).clicked() {
                            config.auto_check_updates = !config.auto_check_updates;
                            config.save();
                            ui.close_menu();
                        }

                        ui.separator();
                        if ui.button("Check for Updates...").clicked() {
                            actions.push(Action::CheckForUpdates { silent: false });
                            ui.close_menu();
                        }
                        if ui.button("Shortcuts & Help (F1)").clicked() {
                            actions.push(Action::OpenHelp);
                            ui.close_menu();
                        }
                        if ui.button("About Vibrain Commander").clicked() {
                            actions.push(Action::OpenAbout);
                            ui.close_menu();
                        }
                    });

                    pane_menu(ui, "Right", PaneSide::Right, pal, actions);
                });

                // Right-aligned sharp icon-only action buttons
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.spacing_mut().item_spacing.x = 5.0;

                    if icon_btn(
                        ui,
                        "btn_help",
                        "Shortcuts & Help (F1)",
                        false,
                        pal,
                        |p, r, c, _bg| theme::draw_icon_help(p, r, c),
                    ) {
                        actions.push(Action::OpenHelp);
                    }

                    let classic_now = config.classic_mode;
                    let theme_tip = if classic_now {
                        "Switch to Light Theme"
                    } else {
                        "Switch to Classic (Norton Commander) Theme"
                    };
                    if icon_btn(
                        ui,
                        "btn_theme",
                        theme_tip,
                        classic_now,
                        pal,
                        |p, r, c, bg| theme::draw_icon_theme(p, r, c, bg, classic_now),
                    ) {
                        actions.push(Action::ToggleTheme);
                    }

                    let show_hidden = config.show_hidden;
                    if icon_btn(
                        ui,
                        "btn_hidden",
                        if show_hidden {
                            "Hide Hidden & System Files (Ctrl+H)"
                        } else {
                            "Show Hidden & System Files (Ctrl+H)"
                        },
                        show_hidden,
                        pal,
                        |p, r, c, _bg| theme::draw_icon_eye(p, r, c, show_hidden),
                    ) {
                        actions.push(Action::ToggleHidden);
                    }

                    if icon_btn(
                        ui,
                        "btn_refresh",
                        "Refresh Active Panel (Ctrl+R)",
                        false,
                        pal,
                        |p, r, c, _bg| theme::draw_icon_refresh(p, r, c),
                    ) {
                        actions.push(Action::RefreshActive);
                    }

                    if icon_btn(
                        ui,
                        "btn_swap",
                        "Swap Left & Right Panels (Ctrl+U)",
                        false,
                        pal,
                        |p, r, c, _bg| theme::draw_icon_swap(p, r, c),
                    ) {
                        actions.push(Action::SwapPanels);
                    }

                    if icon_btn(
                        ui,
                        "btn_sftp",
                        "SFTP Site Manager / Connect (Ctrl+K)",
                        any_sftp_connected,
                        pal,
                        |p, r, c, _bg| theme::draw_icon_sftp(p, r, c),
                    ) {
                        actions.push(Action::OpenSftpManager(active_side));
                    }

                    if let Some(ver) = available_update_ver {
                        if ui
                            .add(
                                egui::Button::new(
                                    RichText::new(format!("Update {}", ver))
                                        .font(theme::mono_font(11.5))
                                        .color(egui::Color32::WHITE)
                                        .strong(),
                                )
                                .fill(theme::GOOGLE_GREEN)
                                .stroke(Stroke::NONE)
                                .rounding(Rounding::ZERO)
                                .min_size(Vec2::new(0.0, 26.0)),
                            )
                            .on_hover_text("New Vibrain Commander version available — click to install silently")
                            .clicked()
                        {
                            actions.push(Action::OpenUpdateModal);
                        }
                    }
                });
            });
        });
}

fn icon_btn(
    ui: &mut egui::Ui,
    id: &str,
    tooltip: &str,
    active: bool,
    pal: &Palette,
    draw_icon: impl FnOnce(&egui::Painter, egui::Rect, egui::Color32, egui::Color32),
) -> bool {
    let (rect, resp) = ui.allocate_exact_size(Vec2::splat(28.0), Sense::click());
    let resp = resp.on_hover_text(tooltip);

    let (bg, fg, border) = if active {
        (pal.cursor_active_bg, pal.cursor_active_fg, pal.active_ring)
    } else if resp.hovered() {
        (pal.surface_chip, pal.text_primary, pal.active_ring)
    } else {
        (pal.card_bg, pal.text_secondary, pal.border)
    };

    ui.painter().rect_filled(rect, Rounding::ZERO, bg);
    ui.painter()
        .rect_stroke(rect, Rounding::ZERO, Stroke::new(1.0_f32, border));
    draw_icon(ui.painter(), rect, fg, bg);

    let _ = id;
    resp.clicked()
}

fn pane_menu(
    ui: &mut egui::Ui,
    title: &str,
    side: PaneSide,
    pal: &Palette,
    actions: &mut Vec<Action>,
) {
    let drive_key = match side {
        PaneSide::Left => "Alt+F1",
        PaneSide::Right => "Alt+F2",
    };

    ui.menu_button(menu_text(title, pal), |ui| {
        if ui.button(format!("Switch Drive...     {}", drive_key)).clicked() {
            actions.push(Action::OpenDrivePicker(side));
            ui.close_menu();
        }
        ui.separator();
        if ui.button("Sort by Name        Ctrl+F3").clicked() {
            actions.push(Action::SetSort(side, SortKey::Name));
            ui.close_menu();
        }
        if ui.button("Sort by Extension   Ctrl+F4").clicked() {
            actions.push(Action::SetSort(side, SortKey::Extension));
            ui.close_menu();
        }
        if ui.button("Sort by Modified    Ctrl+F5").clicked() {
            actions.push(Action::SetSort(side, SortKey::Modified));
            ui.close_menu();
        }
        if ui.button("Sort by Size        Ctrl+F6").clicked() {
            actions.push(Action::SetSort(side, SortKey::Size));
            ui.close_menu();
        }
        if ui.button("Unsorted            Ctrl+F7").clicked() {
            actions.push(Action::SetSort(side, SortKey::Unsorted));
            ui.close_menu();
        }
        ui.separator();
        if ui.button("Refresh             Ctrl+R").clicked() {
            actions.push(Action::FocusPane(side));
            actions.push(Action::RefreshActive);
            ui.close_menu();
        }
    });
}

fn menu_text(text: &str, pal: &Palette) -> RichText {
    RichText::new(text)
        .font(theme::ui_font(theme::FONT_SIZE_MAIN))
        .color(pal.text_primary)
}
