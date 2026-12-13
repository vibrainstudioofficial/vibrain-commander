use crate::action::Action;
use crate::theme::{self, Palette};
use egui::{Context, Key, RichText, Rounding, Stroke, TextEdit, TopBottomPanel};

pub struct CmdLineResult {
    pub focused: bool,
}

#[allow(clippy::too_many_arguments)]
pub fn show_cmdline(
    ctx: &Context,
    active_dir_display: &str,
    cmdline_input: &mut String,
    history: &[String],
    history_idx: &mut Option<usize>,
    status_toast: Option<&str>,
    pal: &Palette,
    actions: &mut Vec<Action>,
) -> CmdLineResult {
    let mut focused = false;

    TopBottomPanel::bottom("google_cmdline")
        .exact_height(38.0)
        .frame(
            egui::Frame::none()
                .fill(pal.canvas_bg)
                .inner_margin(egui::Margin::symmetric(12.0, 4.0)),
        )
        .show(ctx, |ui| {
            let full = ui.available_rect_before_wrap();
            let toast_w = if status_toast.is_some() { 290.0 } else { 0.0 };
            let bar_w = (full.width() - toast_w - if status_toast.is_some() { 8.0 } else { 0.0 }).max(240.0);

            ui.horizontal_centered(|ui| {
                // Rounded Material Terminal Input Pill
                egui::Frame::none()
                    .fill(pal.card_bg)
                    .rounding(Rounding::ZERO)
                    .stroke(Stroke::new(1.0_f32, pal.border))
                    .inner_margin(egui::Margin::symmetric(10.0, 4.0))
                    .show(ui, |ui| {
                        ui.set_min_width(bar_w - 22.0);
                        ui.set_max_width(bar_w - 22.0);
                        ui.horizontal_centered(|ui| {
                            ui.label(
                                RichText::new(">_")
                                    .font(theme::mono_font(12.5))
                                    .color(theme::GOOGLE_GREEN)
                                    .strong(),
                            );

                            let prompt = if active_dir_display.len() > 36 {
                                let tail = &active_dir_display[active_dir_display.len() - 33..];
                                format!("…{}", tail)
                            } else {
                                active_dir_display.to_string()
                            };
                            ui.label(
                                RichText::new(prompt)
                                    .font(theme::mono_font(12.0))
                                    .color(pal.text_secondary),
                            );

                            let resp = ui.add(
                                TextEdit::singleline(cmdline_input)
                                    .id_salt("google_cmdline_input")
                                    .font(theme::mono_font(13.0))
                                    .text_color(pal.text_primary)
                                    .hint_text("Run shell command or 'cd <path>'...")
                                    .frame(false)
                                    .desired_width(ui.available_width()),
                            );

                            if resp.has_focus() {
                                focused = true;

                                if ui.input(|i| i.key_pressed(Key::Escape)) {
                                    cmdline_input.clear();
                                    *history_idx = None;
                                    resp.surrender_focus();
                                } else if ui.input(|i| i.key_pressed(Key::Enter)) {
                                    if !cmdline_input.trim().is_empty() {
                                        actions.push(Action::ExecuteCommandLine);
                                    }
                                    resp.surrender_focus();
                                } else if ui.input(|i| i.modifiers.alt && i.key_pressed(Key::ArrowUp))
                                    && !history.is_empty()
                                {
                                    let next = match *history_idx {
                                        None => history.len() - 1,
                                        Some(0) => 0,
                                        Some(idx) => idx - 1,
                                    };
                                    *history_idx = Some(next);
                                    *cmdline_input = history[next].clone();
                                } else if ui
                                    .input(|i| i.modifiers.alt && i.key_pressed(Key::ArrowDown))
                                    && !history.is_empty()
                                {
                                    if let Some(idx) = *history_idx {
                                        if idx + 1 < history.len() {
                                            *history_idx = Some(idx + 1);
                                            *cmdline_input = history[idx + 1].clone();
                                        } else {
                                            *history_idx = None;
                                            cmdline_input.clear();
                                        }
                                    }
                                }
                            }
                        });
                    });

                // Material Snackbar Toast Pill on the right
                if let Some(toast) = status_toast {
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        egui::Frame::none()
                            .fill(pal.toast_bg)
                            .rounding(Rounding::ZERO)
                            .inner_margin(egui::Margin::symmetric(12.0, 4.0))
                            .show(ui, |ui| {
                                ui.label(
                                    RichText::new(toast)
                                        .font(theme::ui_font(12.5))
                                        .color(pal.toast_fg),
                                );
                            });
                    });
                }
            });
        });

    CmdLineResult { focused }
}
