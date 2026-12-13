use crate::action::PaneSide;
use crate::config::SftpSiteProfile;
use crate::sftp::{SftpAuth, SftpConnectParams};
use crate::state::modal::SftpManagerState;
use crate::theme::{self, Palette};
use crate::ui::modals::ModalOutcome;
use crate::ui::{material_button, show_material_dialog, ButtonStyle};
use egui::{Align2, Context, Key, Pos2, RichText, Rounding, Sense, Stroke, TextEdit, Vec2};
use std::path::PathBuf;

pub fn show_sftp_manager(
    ctx: &Context,
    state: &mut SftpManagerState,
    sites: &mut Vec<SftpSiteProfile>,
    sites_dirty: &mut bool,
    pal: &Palette,
) -> ModalOutcome {
    let mut outcome = ModalOutcome::None;

    if ctx.input(|i| i.key_pressed(Key::Escape)) {
        return ModalOutcome::Close;
    }

    show_material_dialog(
        ctx,
        "modal_sftp_manager",
        "SFTP Site Manager (Ctrl+K)",
        theme::GOOGLE_GREEN,
        pal,
        680.0,
        |ui| {
            ui.horizontal_top(|ui| {
                // LEFT COLUMN: Saved Sites List
                ui.vertical(|ui| {
                    ui.set_min_width(190.0);
                    ui.set_max_width(190.0);

                    ui.horizontal(|ui| {
                        ui.label(
                            RichText::new("Saved Sites")
                                .font(theme::ui_font(13.0))
                                .color(pal.text_primary)
                                .strong(),
                        );
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui
                                .add(
                                    egui::Button::new(
                                        RichText::new("+ New")
                                            .font(theme::ui_font(12.0))
                                            .color(pal.primary_btn_fg),
                                    )
                                    .fill(pal.primary_btn_bg)
                                    .stroke(Stroke::NONE)
                                    .rounding(Rounding::ZERO),
                                )
                                .clicked()
                            {
                                state.clear_for_new();
                            }
                        });
                    });

                    ui.add_space(6.0);

                    egui::Frame::none()
                        .fill(pal.surface_alt)
                        .stroke(Stroke::new(1.0_f32, pal.border))
                        .rounding(Rounding::ZERO)
                        .inner_margin(egui::Margin::same(4.0))
                        .show(ui, |ui| {
                            egui::ScrollArea::vertical()
                                .id_salt("sftp_sites_scroll")
                                .max_height(265.0)
                                .min_scrolled_height(265.0)
                                .show(ui, |ui| {
                                    if sites.is_empty() {
                                        ui.add_space(12.0);
                                        ui.label(
                                            RichText::new("No saved sites yet.\nFill form & click Save.")
                                                .font(theme::ui_font(12.0))
                                                .color(pal.text_muted),
                                        );
                                    } else {
                                        let mut clicked_idx = None;
                                        for (idx, site) in sites.iter().enumerate() {
                                            let is_sel = state.selected_site == Some(idx);
                                            let (rect, resp) = ui.allocate_exact_size(
                                                Vec2::new(ui.available_width(), 38.0),
                                                Sense::click(),
                                            );
                                            let bg = if is_sel {
                                                pal.cursor_active_bg
                                            } else if resp.hovered() {
                                                pal.row_hover_bg
                                            } else {
                                                egui::Color32::TRANSPARENT
                                            };
                                            ui.painter().rect_filled(rect, Rounding::ZERO, bg);
                                            if is_sel {
                                                ui.painter().rect_stroke(
                                                    rect,
                                                    Rounding::ZERO,
                                                    Stroke::new(1.0_f32, pal.active_ring),
                                                );
                                            }
                                            ui.painter().text(
                                                Pos2::new(rect.left() + 6.0, rect.top() + 12.0),
                                                Align2::LEFT_CENTER,
                                                &site.name,
                                                theme::ui_font(13.0),
                                                if is_sel {
                                                    pal.cursor_active_fg
                                                } else {
                                                    pal.text_primary
                                                },
                                            );
                                            ui.painter().text(
                                                Pos2::new(rect.left() + 6.0, rect.bottom() - 10.0),
                                                Align2::LEFT_CENTER,
                                                format!("{}@{}", site.username, site.host),
                                                theme::mono_font(11.0),
                                                pal.text_secondary,
                                            );
                                            if resp.clicked() {
                                                clicked_idx = Some(idx);
                                            }
                                        }
                                        if let Some(idx) = clicked_idx {
                                            state.load_profile(idx, &sites[idx]);
                                        }
                                    }
                                });
                        });
                });

                ui.add_space(12.0);

                // RIGHT COLUMN: Connection Form
                ui.vertical(|ui| {
                    let form_w = 430.0;
                    ui.set_min_width(form_w);
                    ui.set_max_width(form_w);

                    // Target Panel Selector
                    ui.horizontal(|ui| {
                        ui.label(
                            RichText::new("Open in:")
                                .font(theme::ui_font(13.0))
                                .color(pal.text_secondary),
                        );
                        if seg_btn(ui, "Left Panel", state.target_side == PaneSide::Left, pal) {
                            state.target_side = PaneSide::Left;
                        }
                        if seg_btn(ui, "Right Panel", state.target_side == PaneSide::Right, pal) {
                            state.target_side = PaneSide::Right;
                        }
                    });
                    ui.add_space(6.0);

                    // Site Name
                    labeled_input(ui, "Site Name:", "sftp_name", &mut state.name, "My Linux Server", false, false, pal);
                    ui.add_space(4.0);

                    // Host & Port
                    ui.horizontal(|ui| {
                        ui.vertical(|ui| {
                            ui.label(RichText::new("Host / IP:").font(theme::ui_font(12.0)).color(pal.text_secondary));
                            let resp = box_input(ui, "sftp_host", &mut state.host, "192.168.1.10 or example.com", 320.0, false, pal);
                            if state.needs_focus {
                                resp.request_focus();
                                state.needs_focus = false;
                            }
                        });
                        ui.add_space(6.0);
                        ui.vertical(|ui| {
                            ui.label(RichText::new("Port:").font(theme::ui_font(12.0)).color(pal.text_secondary));
                            box_input(ui, "sftp_port", &mut state.port, "22", 80.0, false, pal);
                        });
                    });
                    ui.add_space(4.0);

                    // Username & Remote Path
                    ui.horizontal(|ui| {
                        ui.vertical(|ui| {
                            ui.label(RichText::new("Username:").font(theme::ui_font(12.0)).color(pal.text_secondary));
                            box_input(ui, "sftp_user", &mut state.username, "root", 200.0, false, pal);
                        });
                        ui.add_space(6.0);
                        ui.vertical(|ui| {
                            ui.label(RichText::new("Initial Remote Path:").font(theme::ui_font(12.0)).color(pal.text_secondary));
                            box_input(ui, "sftp_dir", &mut state.initial_dir, ". or /var/www", 200.0, false, pal);
                        });
                    });
                    ui.add_space(6.0);

                    // Auth Method Toggle
                    ui.horizontal(|ui| {
                        ui.label(
                            RichText::new("Auth:")
                                .font(theme::ui_font(13.0))
                                .color(pal.text_secondary),
                        );
                        if seg_btn(ui, "Password", !state.use_key, pal) {
                            state.use_key = false;
                        }
                        if seg_btn(ui, "SSH Private Key", state.use_key, pal) {
                            state.use_key = true;
                        }
                    });
                    ui.add_space(4.0);

                    let mut enter_submit = false;
                    if !state.use_key {
                        let resp = labeled_input(
                            ui,
                            "Password (not saved to disk):",
                            "sftp_pass",
                            &mut state.password,
                            "Enter SSH password",
                            true,
                            false,
                            pal,
                        );
                        if (resp.has_focus() || resp.lost_focus())
                            && ui.input(|i| i.key_pressed(Key::Enter))
                        {
                            enter_submit = true;
                        }
                    } else {
                        labeled_input(
                            ui,
                            "Private Key Path:",
                            "sftp_keypath",
                            &mut state.key_path,
                            r"C:\Users\...\id_ed25519",
                            false,
                            false,
                            pal,
                        );
                        ui.add_space(4.0);
                        let resp = labeled_input(
                            ui,
                            "Key Passphrase (optional):",
                            "sftp_keypass",
                            &mut state.password,
                            "Leave empty if unencrypted",
                            true,
                            false,
                            pal,
                        );
                        if (resp.has_focus() || resp.lost_focus())
                            && ui.input(|i| i.key_pressed(Key::Enter))
                        {
                            enter_submit = true;
                        }
                    }

                    if let Some(ref err) = state.error {
                        ui.add_space(6.0);
                        egui::Frame::none()
                            .fill(pal.danger_tint)
                            .stroke(Stroke::new(1.0_f32, theme::GOOGLE_RED))
                            .rounding(Rounding::ZERO)
                            .inner_margin(egui::Margin::symmetric(8.0, 5.0))
                            .show(ui, |ui| {
                                ui.label(
                                    RichText::new(err)
                                        .font(theme::ui_font(12.0))
                                        .color(theme::GOOGLE_RED),
                                );
                            });
                    }

                    ui.add_space(12.0);
                    ui.horizontal(|ui| {
                        let connect_clicked =
                            material_button(ui, "Connect", ButtonStyle::Primary, false, pal)
                                .clicked()
                                || enter_submit;
                        if connect_clicked {
                            match build_connect_params(state) {
                                Ok(params) => {
                                    outcome = ModalOutcome::StartSftpConnect {
                                        side: state.target_side,
                                        params,
                                    };
                                }
                                Err(msg) => {
                                    state.error = Some(msg);
                                }
                            }
                        }

                        if material_button(ui, "Save Site", ButtonStyle::Tonal, false, pal).clicked()
                        {
                            match build_profile(state) {
                                Ok(profile) => {
                                    if let Some(idx) = state.selected_site {
                                        if idx < sites.len() {
                                            sites[idx] = profile;
                                        }
                                    } else {
                                        sites.push(profile);
                                        state.selected_site = Some(sites.len() - 1);
                                    }
                                    *sites_dirty = true;
                                    state.error = None;
                                }
                                Err(msg) => state.error = Some(msg),
                            }
                        }

                        if let Some(idx) = state.selected_site {
                            if idx < sites.len()
                                && material_button(ui, "Delete", ButtonStyle::Danger, false, pal)
                                    .clicked()
                            {
                                sites.remove(idx);
                                *sites_dirty = true;
                                state.clear_for_new();
                            }
                        }

                        if material_button(ui, "Cancel", ButtonStyle::Outlined, false, pal).clicked()
                        {
                            outcome = ModalOutcome::Close;
                        }
                    });
                });
            });
        },
    );

    outcome
}

pub fn show_sftp_connecting(ctx: &Context, endpoint: &str, pal: &Palette) -> ModalOutcome {
    let mut outcome = ModalOutcome::None;

    if ctx.input(|i| i.key_pressed(Key::Escape)) {
        return ModalOutcome::CancelSftpConnect;
    }

    show_material_dialog(
        ctx,
        "modal_sftp_connecting",
        "Connecting via SFTP...",
        theme::GOOGLE_GREEN,
        pal,
        420.0,
        |ui| {
            ui.label(
                RichText::new(format!("Establishing SSH/SFTP session to {}", endpoint))
                    .color(pal.text_secondary),
            );
            ui.add_space(12.0);
            ui.horizontal(|ui| {
                if material_button(ui, "Cancel (Esc)", ButtonStyle::Tonal, false, pal).clicked() {
                    outcome = ModalOutcome::CancelSftpConnect;
                }
            });
        },
    );

    outcome
}

fn seg_btn(ui: &mut egui::Ui, label: &str, active: bool, pal: &Palette) -> bool {
    let (bg, fg, border) = if active {
        (pal.cursor_active_bg, pal.cursor_active_fg, pal.active_ring)
    } else {
        (pal.surface_alt, pal.text_secondary, pal.border)
    };
    ui.add(
        egui::Button::new(RichText::new(label).font(theme::ui_font(12.5)).color(fg))
            .fill(bg)
            .stroke(Stroke::new(1.0_f32, border))
            .rounding(Rounding::ZERO),
    )
    .clicked()
}

#[allow(clippy::too_many_arguments)]
fn labeled_input(
    ui: &mut egui::Ui,
    label: &str,
    id: &str,
    val: &mut String,
    hint: &str,
    is_password: bool,
    _focus: bool,
    pal: &Palette,
) -> egui::Response {
    ui.label(
        RichText::new(label)
            .font(theme::ui_font(12.0))
            .color(pal.text_secondary),
    );
    box_input(ui, id, val, hint, ui.available_width() - 4.0, is_password, pal)
}

fn box_input(
    ui: &mut egui::Ui,
    id: &str,
    val: &mut String,
    hint: &str,
    width: f32,
    is_password: bool,
    pal: &Palette,
) -> egui::Response {
    let mut inner = None;
    egui::Frame::none()
        .fill(pal.surface_alt)
        .stroke(Stroke::new(1.0_f32, pal.border))
        .rounding(Rounding::ZERO)
        .inner_margin(egui::Margin::symmetric(8.0, 5.0))
        .show(ui, |ui| {
            let resp = ui.add(
                TextEdit::singleline(val)
                    .id_salt(id)
                    .font(theme::mono_font(13.0))
                    .text_color(pal.text_primary)
                    .hint_text(hint)
                    .password(is_password)
                    .frame(false)
                    .desired_width((width - 16.0).max(60.0)),
            );
            inner = Some(resp);
        });
    inner.unwrap()
}

fn build_profile(state: &SftpManagerState) -> Result<SftpSiteProfile, String> {
    let raw_host = state.host.trim();
    let host = raw_host
        .strip_prefix("sftp://")
        .or_else(|| raw_host.strip_prefix("ssh://"))
        .unwrap_or(raw_host)
        .trim_end_matches('/');
    let user = state.username.trim();
    if host.is_empty() {
        return Err("Host is required.".to_string());
    }
    if user.is_empty() {
        return Err("Username is required.".to_string());
    }
    let port: u16 = state
        .port
        .trim()
        .parse()
        .map_err(|_| "Port must be a valid number (1-65535).".to_string())?;

    let name = if state.name.trim().is_empty() {
        format!("{}@{}", user, host)
    } else {
        state.name.trim().to_string()
    };

    Ok(SftpSiteProfile {
        name,
        host: host.to_string(),
        port,
        username: user.to_string(),
        use_key: state.use_key,
        key_path: state.key_path.trim().to_string(),
        initial_dir: if state.initial_dir.trim().is_empty() {
            ".".to_string()
        } else {
            state.initial_dir.trim().to_string()
        },
    })
}

fn build_connect_params(state: &SftpManagerState) -> Result<SftpConnectParams, String> {
    let profile = build_profile(state)?;
    let auth = if profile.use_key {
        if profile.key_path.is_empty() {
            return Err("SSH private key path is required.".to_string());
        }
        SftpAuth::PrivateKey {
            key_path: PathBuf::from(&profile.key_path),
            passphrase: if state.password.is_empty() {
                None
            } else {
                Some(state.password.clone())
            },
        }
    } else {
        SftpAuth::Password(state.password.clone())
    };

    Ok(SftpConnectParams {
        host: profile.host,
        port: profile.port,
        username: profile.username,
        auth,
        initial_dir: profile.initial_dir,
    })
}
