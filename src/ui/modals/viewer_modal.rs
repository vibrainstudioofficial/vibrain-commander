use crate::fs::entry::{clean_display_path, format_size_human};
use crate::state::modal::ViewerModalState;
use crate::theme::{self, Palette};
use crate::ui::modals::ModalOutcome;
use egui::{Align2, Color32, Context, Key, Pos2, RichText, Rounding, Stroke, TextEdit, Vec2};

pub fn show_viewer_modal(
    ctx: &Context,
    state: &mut ViewerModalState,
    pal: &Palette,
) -> ModalOutcome {
    let mut close = false;

    if !state.search_open {
        ctx.input(|i| {
            if i.key_pressed(Key::Escape) || i.key_pressed(Key::F10) || i.key_pressed(Key::F3) {
                if !state.search_matches.is_empty() && i.key_pressed(Key::F3) {
                    state.next_match();
                } else {
                    close = true;
                }
            }
            if i.key_pressed(Key::F2) || i.key_pressed(Key::W) {
                state.word_wrap = !state.word_wrap;
            }
            if i.key_pressed(Key::F4) || i.key_pressed(Key::H) {
                state.hex_mode = !state.hex_mode;
                if !state.hex_mode {
                    state.content.ensure_text_lines();
                }
                state.update_search();
            }
            if i.key_pressed(Key::L) {
                state.show_line_numbers = !state.show_line_numbers;
            }
            if i.key_pressed(Key::F7) || (i.modifiers.ctrl && i.key_pressed(Key::F)) {
                state.search_open = true;
            }
            if i.key_pressed(Key::N) && !state.search_matches.is_empty() {
                state.next_match();
            }
        });
    }

    if close {
        return ModalOutcome::Close;
    }

    let screen = ctx.screen_rect();
    egui::Area::new(egui::Id::new("viewer_scrim"))
        .order(egui::Order::Middle)
        .fixed_pos(screen.min)
        .interactable(true)
        .show(ctx, |ui| {
            let (rect, _) = ui.allocate_exact_size(screen.size(), egui::Sense::click());
            ui.painter().rect_filled(
                rect,
                Rounding::ZERO,
                Color32::from_black_alpha(if pal.classic { 150 } else { 95 }),
            );
        });

    let viewer_rect = screen.shrink(28.0);
    let mut clicked_close = false;

    egui::Window::new("google_viewer_modal")
        .id(egui::Id::new("google_viewer_modal"))
        .title_bar(false)
        .resizable(false)
        .collapsible(false)
        .fixed_rect(viewer_rect)
        .order(egui::Order::Foreground)
        .frame(
            egui::Frame::none()
                .fill(pal.card_bg)
                .rounding(Rounding::ZERO)
                .stroke(Stroke::new(1.5_f32, pal.border))
                .inner_margin(egui::Margin::same(14.0)),
        )
        .show(ctx, |ui| {
            // Top Header Toolbar
            ui.horizontal(|ui| {
                let (dot, _) = ui.allocate_exact_size(Vec2::new(4.0, 16.0), egui::Sense::hover());
                ui.painter().rect_filled(dot, Rounding::ZERO, theme::GOOGLE_BLUE);

                let trunc = if state.content.truncated {
                    " · truncated at 2 MB"
                } else {
                    ""
                };
                ui.label(
                    RichText::new(clean_display_path(&state.content.path))
                        .font(theme::ui_font(15.0))
                        .color(pal.text_primary)
                        .strong(),
                );
                ui.label(
                    RichText::new(format!(
                        "({}{})",
                        format_size_human(state.content.total_size),
                        trunc
                    ))
                    .font(theme::ui_font(12.5))
                    .color(pal.text_secondary),
                );

                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if pill_toggle(ui, "Close (Esc)", false, pal).clicked() {
                        clicked_close = true;
                    }
                    if pill_toggle(ui, "Search (F7)", state.search_open, pal).clicked() {
                        state.search_open = !state.search_open;
                    }
                    if pill_toggle(ui, if state.hex_mode { "Hex" } else { "Text" }, state.hex_mode, pal)
                        .clicked()
                    {
                        state.hex_mode = !state.hex_mode;
                        if !state.hex_mode {
                            state.content.ensure_text_lines();
                        }
                        state.update_search();
                    }
                    if pill_toggle(ui, "Wrap", state.word_wrap, pal).clicked() {
                        state.word_wrap = !state.word_wrap;
                    }
                    if pill_toggle(ui, "Lines", state.show_line_numbers, pal).clicked() {
                        state.show_line_numbers = !state.show_line_numbers;
                    }
                });
            });

            ui.add_space(6.0);
            ui.separator();

            // Optional Search Bar
            if state.search_open {
                ui.add_space(4.0);
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("Find:")
                            .color(theme::GOOGLE_BLUE)
                            .strong(),
                    );
                    let resp = ui.add(
                        TextEdit::singleline(&mut state.search_query)
                            .id_salt("viewer_search_input")
                            .font(theme::mono_font(13.0))
                            .text_color(pal.text_primary)
                            .desired_width(280.0),
                    );
                    resp.request_focus();
                    if resp.changed() {
                        state.update_search();
                    }
                    if ui.input(|i| i.key_pressed(Key::Escape)) {
                        state.search_open = false;
                    } else if ui.input(|i| i.key_pressed(Key::Enter)) {
                        state.search_open = false;
                        state.next_match();
                    }

                    let info = if state.search_query.is_empty() {
                        String::new()
                    } else if state.search_matches.is_empty() {
                        "No matches".to_string()
                    } else {
                        format!(
                            "Match {} of {} (press N for next)",
                            state.current_match + 1,
                            state.search_matches.len()
                        )
                    };
                    ui.label(RichText::new(info).color(pal.text_secondary));
                });
                ui.add_space(4.0);
            }

            // Code/Text Surface (zero-clone borrow per frame + O(1) match lookup)
            let body_h = (ui.available_height() - 6.0).max(100.0);
            let line_h = 20.0;
            let scroll_target = state.scroll_to_line.take();
            let word_wrap = state.word_wrap;
            let hex_mode = state.hex_mode;
            let show_line_numbers = state.show_line_numbers;
            let lines = state.active_lines();
            let match_set = &state.search_match_set;

            egui::Frame::none()
                .fill(pal.surface_alt)
                .rounding(Rounding::ZERO)
                .stroke(Stroke::new(1.0_f32, pal.divider))
                .inner_margin(egui::Margin::same(8.0))
                .show(ui, |ui| {
                    let mut scroll = egui::ScrollArea::both()
                        .id_salt("viewer_scroll")
                        .max_height((body_h - 18.0).max(80.0))
                        .auto_shrink([false, false]);

                    if let Some(target_line) = scroll_target {
                        scroll = scroll
                            .vertical_scroll_offset((target_line as f32 * line_h - 60.0).max(0.0));
                    }

                    if word_wrap && !hex_mode {
                        scroll.show(ui, |ui| {
                            for (idx, line) in lines.iter().enumerate() {
                                let is_match = match_set.contains(&idx);
                                let text = if show_line_numbers {
                                    format!("{:>5}  {}", idx + 1, line)
                                } else {
                                    line.clone()
                                };
                                let mut rt = RichText::new(text)
                                    .font(theme::mono_font(13.0))
                                    .color(pal.text_primary);
                                if is_match {
                                    rt = rt.background_color(pal.search_match_bg);
                                }
                                ui.label(rt);
                            }
                        });
                    } else {
                        scroll.show_rows(ui, line_h, lines.len(), |ui, range| {
                            ui.spacing_mut().item_spacing.y = 0.0;
                            let w = ui.available_width();
                            for idx in range {
                                let line = &lines[idx];
                                let is_match = match_set.contains(&idx);
                                let (r, _) = ui.allocate_exact_size(
                                    Vec2::new(w, line_h),
                                    egui::Sense::hover(),
                                );
                                if is_match {
                                    ui.painter().rect_filled(
                                        r,
                                        Rounding::ZERO,
                                        pal.search_match_bg,
                                    );
                                }
                                let mut x = r.left() + 4.0;
                                if show_line_numbers && !hex_mode {
                                    ui.painter().text(
                                        Pos2::new(x, r.center().y),
                                        Align2::LEFT_CENTER,
                                        format!("{:>5}", idx + 1),
                                        theme::mono_font(12.5),
                                        pal.text_muted,
                                    );
                                    x += 54.0;
                                }
                                ui.painter().text(
                                    Pos2::new(x, r.center().y),
                                    Align2::LEFT_CENTER,
                                    line,
                                    theme::mono_font(13.0),
                                    pal.text_primary,
                                );
                            }
                        });
                    }
                });
        });

    if clicked_close {
        ModalOutcome::Close
    } else {
        ModalOutcome::None
    }
}

fn pill_toggle(ui: &mut egui::Ui, label: &str, active: bool, pal: &Palette) -> egui::Response {
    let (bg, fg) = if active {
        (pal.cursor_active_bg, pal.cursor_active_fg)
    } else {
        (pal.surface_chip, pal.text_primary)
    };
    ui.add(
        egui::Button::new(
            RichText::new(label)
                .font(theme::ui_font(12.5))
                .color(fg),
        )
        .fill(bg)
        .stroke(Stroke::new(1.0_f32, pal.border))
        .rounding(Rounding::ZERO)
        .min_size(Vec2::new(0.0, 26.0)),
    )
}
