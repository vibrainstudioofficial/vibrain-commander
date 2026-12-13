use crate::action::{Action, PaneSide};
use crate::fs::entry::{format_size_exact, format_size_human};
use crate::fs::listing::SortKey;
use crate::sftp::path::remote_breadcrumbs;
use crate::state::pane::PaneState;
use crate::theme::{self, Palette};
use egui::{Align2, Color32, Key, Pos2, Rect, RichText, Rounding, Sense, Stroke, TextEdit, Ui, Vec2};
use std::path::{Component, PathBuf};

pub struct PaneRenderResult {
    pub filter_focused: bool,
}

pub fn show_pane(
    ui: &mut Ui,
    side: PaneSide,
    pane: &mut PaneState,
    is_active: bool,
    human_readable: bool,
    pal: &Palette,
    actions: &mut Vec<Action>,
) -> PaneRenderResult {
    let mut filter_focused = false;
    let card_rect = ui.available_rect_before_wrap().shrink2(Vec2::new(5.0, 2.0));

    // Material Elevated Card surface
    let border_stroke = if is_active {
        Stroke::new(2.0_f32, pal.active_ring)
    } else {
        Stroke::new(1.0_f32, pal.border)
    };
    ui.painter()
        .rect_filled(card_rect, Rounding::ZERO, pal.card_bg);
    ui.painter()
        .rect_stroke(card_rect, Rounding::ZERO, border_stroke);

    // Clicking anywhere on inactive card activates it
    if ui.rect_contains_pointer(card_rect) && ui.input(|i| i.pointer.any_pressed()) && !is_active {
        actions.push(Action::FocusPane(side));
    }

    let inner = card_rect.shrink2(Vec2::new(10.0, 8.0));
    let mut child_ui = ui.new_child(egui::UiBuilder::new().max_rect(inner));

    // 1. Header Bar: Drive Chip + Clickable Breadcrumbs + Filter button
    let header_h = 34.0;
    let (hdr_rect, _) =
        child_ui.allocate_exact_size(Vec2::new(inner.width(), header_h), Sense::hover());
    let mut hdr_ui = child_ui.new_child(egui::UiBuilder::new().max_rect(hdr_rect));
    hdr_ui.horizontal_centered(|ui| {
        ui.spacing_mut().item_spacing.x = 4.0;

        // Active pane colored dot indicator
        let dot_col = if is_active {
            theme::GOOGLE_BLUE_LIGHT
        } else {
            pal.border
        };
        let (drect, _) = ui.allocate_exact_size(Vec2::new(8.0, 14.0), Sense::hover());
        ui.painter().rect_filled(
            Rect::from_center_size(drect.center(), Vec2::splat(7.0)),
            Rounding::ZERO,
            dot_col,
        );

        // Drive / SFTP badge pill button
        if let Some(endpoint) = pane.sftp_endpoint() {
            let sftp_bg = theme::GOOGLE_GREEN;
            if ui
                .add(
                    egui::Button::new(
                        RichText::new(format!("SFTP: {}", endpoint))
                            .font(theme::ui_font(theme::FONT_SIZE_SMALL))
                            .color(Color32::WHITE)
                            .strong(),
                    )
                    .fill(sftp_bg)
                    .stroke(Stroke::NONE)
                    .rounding(Rounding::ZERO)
                    .min_size(Vec2::new(0.0, 24.0)),
                )
                .on_hover_text("Open SFTP Site Manager (Ctrl+K)")
                .clicked()
            {
                actions.push(Action::OpenSftpManager(side));
            }

            if ui
                .add(
                    egui::Button::new(
                        RichText::new("×")
                            .font(theme::ui_font(13.0))
                            .color(theme::GOOGLE_RED)
                            .strong(),
                    )
                    .fill(pal.surface_alt)
                    .stroke(Stroke::new(1.0_f32, pal.border))
                    .rounding(Rounding::ZERO)
                    .min_size(Vec2::new(22.0, 24.0)),
                )
                .on_hover_text("Disconnect SFTP & return to local folder")
                .clicked()
            {
                actions.push(Action::DisconnectSftp(side));
            }

            // Clickable POSIX remote breadcrumbs
            let rcrumbs = remote_breadcrumbs(&pane.remote_dir);
            let max_crumbs = 3usize;
            let skip = rcrumbs.len().saturating_sub(max_crumbs);
            let filter_btn_reserve = 72.0;
            let crumbs_max_x = hdr_rect.right() - filter_btn_reserve;

            if skip > 0 {
                ui.label(
                    RichText::new("...")
                        .font(theme::ui_font(theme::FONT_SIZE_SMALL))
                        .color(pal.text_muted),
                );
            }
            for (idx, (label, rpath)) in rcrumbs.iter().enumerate().skip(skip) {
                if ui.cursor().left() > crumbs_max_x - 36.0 {
                    break;
                }
                if idx > 0 {
                    ui.label(
                        RichText::new("/")
                            .font(theme::mono_font(theme::FONT_SIZE_SMALL))
                            .color(pal.text_muted),
                    );
                }
                let is_last = idx + 1 == rcrumbs.len();
                let shown = truncate_segment(label, 16);
                let txt = RichText::new(shown)
                    .font(theme::mono_font(theme::FONT_SIZE_SMALL))
                    .color(if is_last {
                        pal.text_primary
                    } else {
                        pal.text_secondary
                    });
                let txt = if is_last { txt.strong() } else { txt };
                if ui
                    .add(
                        egui::Button::new(txt)
                            .fill(Color32::TRANSPARENT)
                            .stroke(Stroke::NONE)
                            .rounding(Rounding::ZERO)
                            .min_size(Vec2::new(0.0, 22.0)),
                    )
                    .clicked()
                    && !is_last
                {
                    actions.push(Action::FocusPane(side));
                    actions.push(Action::NavigateRemote(side, rpath.clone()));
                }
            }
        } else {
            let drive_tag = extract_drive_tag(&pane.display_dir());
            let drv_bg = if is_active {
                pal.cursor_active_bg
            } else {
                pal.surface_chip
            };
            let drv_fg = if is_active {
                pal.cursor_active_fg
            } else {
                pal.text_primary
            };
            if ui
                .add(
                    egui::Button::new(
                        RichText::new(&drive_tag)
                            .font(theme::ui_font(theme::FONT_SIZE_SMALL))
                            .color(drv_fg)
                            .strong(),
                    )
                    .fill(drv_bg)
                    .stroke(Stroke::new(1.0_f32, pal.border))
                    .rounding(Rounding::ZERO)
                    .min_size(Vec2::new(0.0, 24.0)),
                )
                .on_hover_text(match side {
                    PaneSide::Left => "Switch Drive (Alt+F1)",
                    PaneSide::Right => "Switch Drive (Alt+F2)",
                })
                .clicked()
            {
                actions.push(Action::OpenDrivePicker(side));
            }

            // Clickable local Breadcrumb segments (show tail crumbs if deep)
            let crumbs = build_breadcrumbs(&pane.current_dir);
            let max_crumbs = 4usize;
            let skip = crumbs.len().saturating_sub(max_crumbs);

            let filter_btn_reserve = 72.0;
            let crumbs_max_x = hdr_rect.right() - filter_btn_reserve;

            if skip > 0 {
                ui.label(
                    RichText::new("...")
                        .font(theme::ui_font(theme::FONT_SIZE_SMALL))
                        .color(pal.text_muted),
                );
            }

            for (idx, (label, path)) in crumbs.iter().enumerate().skip(skip) {
                if ui.cursor().left() > crumbs_max_x - 36.0 {
                    break;
                }
                if idx > 0 {
                    ui.label(
                        RichText::new("›")
                            .font(theme::ui_font(theme::FONT_SIZE_MAIN))
                            .color(pal.text_muted),
                    );
                }
                let is_last = idx + 1 == crumbs.len();
                let shown = truncate_segment(label, 18);
                let txt = RichText::new(shown)
                    .font(theme::ui_font(theme::FONT_SIZE_SMALL))
                    .color(if is_last {
                        pal.text_primary
                    } else {
                        pal.text_secondary
                    });
                let txt = if is_last { txt.strong() } else { txt };

                let resp = ui.add(
                    egui::Button::new(txt)
                        .fill(Color32::TRANSPARENT)
                        .stroke(Stroke::NONE)
                        .rounding(Rounding::ZERO)
                        .min_size(Vec2::new(0.0, 22.0)),
                );
                if resp.clicked() && !is_last {
                    actions.push(Action::FocusPane(side));
                    actions.push(Action::NavigateTo(side, path.clone()));
                }
            }
        }

        // Right-aligned quick Filter toggle button
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            let flt_on = pane.quick_filter_active || !pane.quick_filter.is_empty();
            if ui
                .add(
                    egui::Button::new(
                        RichText::new("Filter")
                            .font(theme::ui_font(12.0))
                            .color(if flt_on {
                                pal.cursor_active_fg
                            } else {
                                pal.text_secondary
                            }),
                    )
                    .fill(if flt_on {
                        pal.cursor_active_bg
                    } else {
                        pal.surface_alt
                    })
                    .stroke(Stroke::new(1.0_f32, pal.border))
                    .rounding(Rounding::ZERO)
                    .min_size(Vec2::new(0.0, 24.0)),
                )
                .on_hover_text("Quick Filter (/ or Ctrl+S)")
                .clicked()
            {
                actions.push(Action::FocusPane(side));
                if flt_on {
                    pane.quick_filter.clear();
                    pane.quick_filter_active = false;
                    pane.rebuild_visible();
                } else {
                    pane.quick_filter_active = true;
                }
            }
        });
    });

    // Subtle divider under header
    child_ui.painter().hline(
        inner.x_range(),
        hdr_rect.bottom() + 2.0,
        Stroke::new(1.0_f32, pal.divider),
    );
    child_ui.add_space(4.0);

    // Optional Quick Filter pill input
    let filter_bar_h = if pane.quick_filter_active || !pane.quick_filter.is_empty() {
        34.0
    } else {
        0.0
    };
    if filter_bar_h > 0.0 {
        let (flt_rect, _) =
            child_ui.allocate_exact_size(Vec2::new(inner.width(), 30.0), Sense::hover());
        child_ui
            .painter()
            .rect_filled(flt_rect, Rounding::ZERO, pal.surface_chip);
        child_ui.painter().rect_stroke(
            flt_rect,
            Rounding::ZERO,
            Stroke::new(1.0_f32, pal.active_ring),
        );
        let mut flt_ui =
            child_ui.new_child(egui::UiBuilder::new().max_rect(flt_rect.shrink2(Vec2::new(10.0, 2.0))));
        flt_ui.horizontal_centered(|ui| {
            ui.label(
                RichText::new("Filter:")
                    .font(theme::ui_font(theme::FONT_SIZE_SMALL))
                    .color(theme::GOOGLE_BLUE_LIGHT)
                    .strong(),
            );
            let resp = ui.add(
                TextEdit::singleline(&mut pane.quick_filter)
                    .font(theme::ui_font(theme::FONT_SIZE_SMALL))
                    .text_color(pal.text_primary)
                    .frame(false)
                    .hint_text("Type filename to filter...")
                    .desired_width(ui.available_width() - 36.0),
            );
            if pane.quick_filter_active && is_active {
                resp.request_focus();
            }
            if resp.changed() {
                pane.rebuild_visible();
                pane.cursor = 0;
                pane.scroll_to_cursor = true;
            }
            if resp.has_focus() {
                filter_focused = true;
                if ui.input(|i| i.key_pressed(Key::Escape)) {
                    pane.quick_filter.clear();
                    pane.quick_filter_active = false;
                    pane.rebuild_visible();
                    resp.surrender_focus();
                } else if ui.input(|i| i.key_pressed(Key::Enter)) {
                    pane.quick_filter_active = false;
                    resp.surrender_focus();
                }
            }
            if ui
                .add(
                    egui::Button::new(
                        RichText::new("×")
                            .font(theme::ui_font(14.0))
                            .color(pal.text_secondary),
                    )
                    .fill(Color32::TRANSPARENT)
                    .stroke(Stroke::NONE),
                )
                .clicked()
            {
                pane.quick_filter.clear();
                pane.quick_filter_active = false;
                pane.rebuild_visible();
            }
        });
        child_ui.add_space(4.0);
    }

    // 2. Column Headers (Name | Size | Modified)
    let col_header_h = 24.0;
    let size_col_w = 92.0;
    let date_col_w = 134.0;
    let scrollbar_pad = 12.0;
    let name_col_w = (inner.width() - size_col_w - date_col_w - scrollbar_pad).max(120.0);

    let (col_rect, _) =
        child_ui.allocate_exact_size(Vec2::new(inner.width(), col_header_h), Sense::hover());
    draw_column_headers(
        &mut child_ui,
        col_rect,
        name_col_w,
        size_col_w,
        pane.sort_by,
        pane.sort_asc,
        side,
        pal,
        actions,
    );
    child_ui.painter().hline(
        inner.x_range(),
        col_rect.bottom(),
        Stroke::new(1.0_f32, pal.divider),
    );
    child_ui.add_space(3.0);

    // 3. Virtualized File List
    let footer_h = 46.0;
    let list_h = (inner.bottom() - child_ui.cursor().top() - footer_h - 4.0).max(40.0);
    let num_rows = pane.visible_indices.len();

    let mut scroll = egui::ScrollArea::vertical()
        .id_salt(("pane_scroll", side as u8))
        .max_height(list_h)
        .auto_shrink([false, false]);

    let scroll_state_id = child_ui.id().with(("scroll_y", side as u8));
    let mut last_scroll_y: f32 = child_ui
        .ctx()
        .data(|d| d.get_temp(scroll_state_id))
        .unwrap_or(0.0);

    if pane.scroll_to_cursor && num_rows > 0 {
        let cursor_top = pane.cursor as f32 * theme::ROW_HEIGHT;
        let cursor_bottom = cursor_top + theme::ROW_HEIGHT;
        if cursor_top < last_scroll_y {
            last_scroll_y = cursor_top;
            scroll = scroll.vertical_scroll_offset(last_scroll_y);
        } else if cursor_bottom > last_scroll_y + list_h {
            last_scroll_y = (cursor_bottom - list_h).max(0.0);
            scroll = scroll.vertical_scroll_offset(last_scroll_y);
        }
        pane.scroll_to_cursor = false;
    }

    let scroll_output = scroll.show_rows(&mut child_ui, theme::ROW_HEIGHT, num_rows, |ui, row_range| {
        ui.spacing_mut().item_spacing.y = 0.0;
        let row_w = ui.available_width();

        for row_idx in row_range {
            let entry_idx = pane.visible_indices[row_idx];
            let entry = &pane.entries[entry_idx];
            let is_cursor = row_idx == pane.cursor;
            let is_selected = pane.selected.contains(&entry.path);

            let (row_rect, resp) =
                ui.allocate_exact_size(Vec2::new(row_w, theme::ROW_HEIGHT), Sense::click());
            let pill_rect = row_rect.shrink2(Vec2::new(2.0, 1.5));

            // Row background pill (active cursor, selected tint, inactive cursor, or hover)
            let row_bg = if is_cursor && is_active {
                Some(pal.cursor_active_bg)
            } else if is_selected {
                Some(pal.selected_bg)
            } else if is_cursor {
                Some(pal.cursor_inactive_bg)
            } else if resp.hovered() {
                Some(pal.row_hover_bg)
            } else {
                None
            };

            if let Some(bg) = row_bg {
                ui.painter().rect_filled(pill_rect, Rounding::ZERO, bg);
            }
            if is_selected {
                let bar = Rect::from_min_size(
                    Pos2::new(pill_rect.left(), pill_rect.top() + 2.0),
                    Vec2::new(3.5, pill_rect.height() - 4.0),
                );
                ui.painter()
                    .rect_filled(bar, Rounding::ZERO, theme::GOOGLE_YELLOW);
            }

            // Crisp vector icon
            let icon_rect = Rect::from_min_size(
                Pos2::new(pill_rect.left() + 10.0, pill_rect.center().y - 9.0),
                Vec2::new(18.0, 18.0),
            );
            theme::draw_entry_icon(ui.painter(), icon_rect, entry, pal);

            // If selected, draw a tiny green/yellow check badge over icon corner
            if is_selected {
                let badge_c = Pos2::new(icon_rect.right() - 1.0, icon_rect.bottom() - 1.0);
                ui.painter().circle_filled(badge_c, 4.5, theme::GOOGLE_GREEN);
                ui.painter().circle_stroke(badge_c, 4.5, Stroke::new(1.0_f32, pal.card_bg));
            }

            let sep1_x = row_rect.left() + name_col_w;
            let sep2_x = sep1_x + size_col_w;

            // Name text (Classic NC uses bright white for folders & bright yellow for selected items!)
            let name_fg = if is_cursor && is_active {
                if pal.classic && is_selected {
                    theme::NC_YELLOW
                } else {
                    pal.cursor_active_fg
                }
            } else if pal.classic && is_selected {
                theme::NC_YELLOW
            } else if entry.is_hidden || entry.is_system {
                pal.text_muted
            } else if pal.classic && (entry.is_dir || entry.is_parent) {
                Color32::WHITE
            } else {
                pal.text_primary
            };

            let name_clip = Rect::from_min_max(
                Pos2::new(icon_rect.right() + 8.0, row_rect.top()),
                Pos2::new(sep1_x - 6.0, row_rect.bottom()),
            );
            let name_font = theme::ui_font(theme::FONT_SIZE_MAIN);
            ui.painter().with_clip_rect(name_clip).text(
                Pos2::new(name_clip.left(), row_rect.center().y),
                Align2::LEFT_CENTER,
                &entry.name,
                name_font,
                name_fg,
            );

            // Size text (tabular monospace, right-aligned)
            let meta_fg = if is_cursor && is_active {
                pal.cursor_active_fg
            } else {
                pal.text_secondary
            };
            let size_str = if entry.is_parent {
                "Up".to_string()
            } else if entry.is_dir {
                if let Some(calc) = pane.calculated_size_for(&entry.path) {
                    if human_readable {
                        format_size_human(calc)
                    } else {
                        format_size_exact(calc)
                    }
                } else {
                    "Folder".to_string()
                }
            } else {
                entry.display_size(human_readable)
            };
            ui.painter().text(
                Pos2::new(sep2_x - 8.0, row_rect.center().y),
                Align2::RIGHT_CENTER,
                size_str,
                theme::mono_font(theme::FONT_SIZE_SMALL),
                meta_fg,
            );

            // Modified date
            ui.painter().text(
                Pos2::new(sep2_x + 8.0, row_rect.center().y),
                Align2::LEFT_CENTER,
                entry.display_modified(),
                theme::mono_font(12.0),
                meta_fg,
            );

            // Mouse interactions
            if resp.clicked() {
                actions.push(Action::FocusPane(side));
                pane.cursor = row_idx;
            }
            if resp.double_clicked() {
                actions.push(Action::FocusPane(side));
                pane.cursor = row_idx;
                actions.push(Action::EnterSelected);
            }
            if resp.secondary_clicked() {
                actions.push(Action::FocusPane(side));
                pane.cursor = row_idx;
                pane.toggle_select_at(row_idx);
            }
        }
    });

    child_ui
        .ctx()
        .data_mut(|d| d.insert_temp(scroll_state_id, scroll_output.state.offset.y));

    // 4. Modern Footer with Selection Badge & Storage Mini-Bar
    let footer_top = inner.bottom() - footer_h;
    child_ui.painter().hline(
        inner.x_range(),
        footer_top,
        Stroke::new(1.0_f32, pal.divider),
    );

    let (sel_count, sel_bytes) = pane.selected_summary();
    let line1_y = footer_top + 13.0;
    let line2_y = footer_top + 34.0;

    if let Some(ref err) = pane.last_error {
        child_ui.painter().text(
            Pos2::new(inner.left() + 4.0, line1_y),
            Align2::LEFT_CENTER,
            format!("Error: {}", err),
            theme::ui_font(theme::FONT_SIZE_SMALL),
            theme::GOOGLE_RED,
        );
    } else if sel_count > 0 {
        let sel_text = format!(
            "{} selected  ·  {}",
            sel_count,
            format_size_human(sel_bytes)
        );
        let galley = child_ui.painter().layout_no_wrap(
            sel_text,
            theme::ui_font(theme::FONT_SIZE_SMALL),
            pal.selected_accent,
        );
        let pill = Rect::from_min_size(
            Pos2::new(inner.left() + 2.0, line1_y - 9.5),
            Vec2::new(galley.size().x + 14.0, 19.0),
        );
        child_ui
            .painter()
            .rect_filled(pill, Rounding::ZERO, pal.selected_bg);
        child_ui.painter().galley(
            Pos2::new(pill.left() + 7.0, pill.center().y - galley.size().y / 2.0),
            galley,
            pal.selected_accent,
        );
    } else if let Some(entry) = pane.current_entry() {
        let detail = if entry.is_parent {
            "Go up to parent folder (Backspace)".to_string()
        } else if entry.is_dir {
            if let Some(calc) = pane.calculated_size_for(&entry.path) {
                format!("{}  ·  Folder  ·  {}", entry.name, format_size_human(calc))
            } else {
                format!("{}  ·  Folder  ·  {}", entry.name, entry.display_modified())
            }
        } else {
            format!(
                "{}  ·  {} ({} B)  ·  {}",
                entry.name,
                format_size_human(entry.size),
                format_size_exact(entry.size),
                entry.display_modified()
            )
        };
        let clip = Rect::from_min_max(
            Pos2::new(inner.left() + 2.0, footer_top + 2.0),
            Pos2::new(inner.right() - 2.0, footer_top + 24.0),
        );
        child_ui.painter().with_clip_rect(clip).text(
            Pos2::new(inner.left() + 4.0, line1_y),
            Align2::LEFT_CENTER,
            detail,
            theme::ui_font(theme::FONT_SIZE_SMALL),
            pal.text_primary,
        );
    }

    // Line 2: Storage Usage Mini-Bar + Drive Info + Sort Pill (O(1) item count)
    let has_parent = pane
        .visible_indices
        .first()
        .is_some_and(|&i| pane.entries[i].is_parent);
    let total_entries = pane.visible_indices.len().saturating_sub(usize::from(has_parent));

    let mut text_x = inner.left() + 4.0;
    if let (Some(free), Some(total)) = (pane.free_space_bytes, pane.total_space_bytes) {
        if total > 0 {
            let used_frac = ((total.saturating_sub(free)) as f32 / total as f32).clamp(0.0, 1.0);
            let bar_rect = Rect::from_min_size(Pos2::new(text_x, line2_y - 3.5), Vec2::new(56.0, 7.0));
            child_ui
                .painter()
                .rect_filled(bar_rect, Rounding::ZERO, pal.surface_chip);
            let bar_color = if used_frac > 0.9 {
                theme::GOOGLE_RED
            } else if used_frac > 0.75 {
                theme::GOOGLE_AMBER
            } else {
                theme::GOOGLE_BLUE_LIGHT
            };
            let fill = Rect::from_min_size(
                bar_rect.min,
                Vec2::new((bar_rect.width() * used_frac).max(4.0), bar_rect.height()),
            );
            child_ui
                .painter()
                .rect_filled(fill, Rounding::ZERO, bar_color);
            text_x = bar_rect.right() + 8.0;
        }
    }

    let drive_info = if let Some(endpoint) = pane.sftp_endpoint() {
        format!("SFTP {} · {} items", endpoint, total_entries)
    } else {
        match (pane.free_space_bytes, pane.total_space_bytes) {
            (Some(free), Some(total)) => {
                if pane.drive_label.is_empty() {
                    format!(
                        "{} items · {} free / {}",
                        total_entries,
                        format_size_human(free),
                        format_size_human(total)
                    )
                } else {
                    format!(
                        "{} items · {} free [{}]",
                        total_entries,
                        format_size_human(free),
                        pane.drive_label
                    )
                }
            }
            _ => format!("{} items", total_entries),
        }
    };

    child_ui.painter().text(
        Pos2::new(text_x, line2_y),
        Align2::LEFT_CENTER,
        drive_info,
        theme::ui_font(12.0),
        pal.text_secondary,
    );

    let sort_arrow = if pane.sort_by == SortKey::Unsorted {
        ""
    } else if pane.sort_asc {
        " ▲"
    } else {
        " ▼"
    };
    let hidden_tag = if pane.show_hidden { " · Hidden" } else { "" };
    let sort_badge = format!("{}{}{}", pane.sort_by.label(), sort_arrow, hidden_tag);
    child_ui.painter().text(
        Pos2::new(inner.right() - 4.0, line2_y),
        Align2::RIGHT_CENTER,
        sort_badge,
        theme::ui_font(12.0),
        pal.text_muted,
    );

    PaneRenderResult { filter_focused }
}

#[allow(clippy::too_many_arguments)]
fn draw_column_headers(
    ui: &mut Ui,
    rect: Rect,
    name_w: f32,
    size_w: f32,
    sort_by: SortKey,
    sort_asc: bool,
    side: PaneSide,
    pal: &Palette,
    actions: &mut Vec<Action>,
) {
    let sep1 = rect.left() + name_w;
    let sep2 = sep1 + size_w;

    let arrow = |k: SortKey| -> &'static str {
        if sort_by == k {
            if sort_asc { " ▲" } else { " ▼" }
        } else {
            ""
        }
    };

    let col_color = |k: SortKey| {
        if pal.classic {
            theme::NC_YELLOW
        } else if sort_by == k {
            pal.active_ring
        } else {
            pal.text_secondary
        }
    };

    let name_rect = Rect::from_min_max(rect.min, Pos2::new(sep1, rect.bottom()));
    let size_rect = Rect::from_min_max(Pos2::new(sep1, rect.top()), Pos2::new(sep2, rect.bottom()));
    let date_rect = Rect::from_min_max(Pos2::new(sep2, rect.top()), rect.max);

    ui.painter().text(
        Pos2::new(name_rect.left() + 34.0, rect.center().y),
        Align2::LEFT_CENTER,
        format!("Name{}", arrow(SortKey::Name)),
        theme::ui_font(12.5),
        col_color(SortKey::Name),
    );
    ui.painter().text(
        Pos2::new(size_rect.right() - 8.0, rect.center().y),
        Align2::RIGHT_CENTER,
        format!("Size{}", arrow(SortKey::Size)),
        theme::ui_font(12.5),
        col_color(SortKey::Size),
    );
    ui.painter().text(
        Pos2::new(date_rect.left() + 8.0, rect.center().y),
        Align2::LEFT_CENTER,
        format!("Modified{}", arrow(SortKey::Modified)),
        theme::ui_font(12.5),
        col_color(SortKey::Modified),
    );

    if ui
        .interact(name_rect, ui.id().with(("col_n", side as u8)), Sense::click())
        .clicked()
    {
        actions.push(Action::SetSort(side, SortKey::Name));
    }
    if ui
        .interact(size_rect, ui.id().with(("col_s", side as u8)), Sense::click())
        .clicked()
    {
        actions.push(Action::SetSort(side, SortKey::Size));
    }
    if ui
        .interact(date_rect, ui.id().with(("col_m", side as u8)), Sense::click())
        .clicked()
    {
        actions.push(Action::SetSort(side, SortKey::Modified));
    }
}

fn extract_drive_tag(display_dir: &str) -> String {
    let mut chars = display_dir.chars();
    if let (Some(c1), Some(':')) = (chars.next(), chars.next()) {
        return format!("{}:\\", c1.to_ascii_uppercase());
    }
    "Drive".to_string()
}

fn build_breadcrumbs(path: &std::path::Path) -> Vec<(String, PathBuf)> {
    let mut crumbs = Vec::new();
    let mut acc = PathBuf::new();

    for comp in path.components() {
        acc.push(comp);
        match comp {
            Component::Prefix(p) => {
                let s = p.as_os_str().to_string_lossy().into_owned();
                let clean = s.strip_prefix(r"\\?\").unwrap_or(&s).to_string();
                crumbs.push((clean, acc.clone()));
            }
            Component::RootDir => {
                if let Some(last) = crumbs.last_mut() {
                    last.1 = acc.clone();
                } else {
                    crumbs.push(("/".to_string(), acc.clone()));
                }
            }
            Component::Normal(seg) => {
                crumbs.push((seg.to_string_lossy().into_owned(), acc.clone()));
            }
            _ => {}
        }
    }
    crumbs
}

fn truncate_segment(s: &str, max_chars: usize) -> String {
    let chars: Vec<char> = s.chars().collect();
    if chars.len() <= max_chars {
        s.to_string()
    } else {
        let head: String = chars[..max_chars.saturating_sub(1)].iter().collect();
        format!("{}…", head)
    }
}
