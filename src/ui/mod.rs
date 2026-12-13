pub mod cmdline;
pub mod fkey_bar;
pub mod menubar;
pub mod modals;
pub mod pane_view;

use crate::theme::{self, Palette};
use egui::{Align2, Color32, Context, Pos2, Rect, Response, RichText, Rounding, Stroke, Ui, Vec2};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ButtonStyle {
    Primary,
    Danger,
    Tonal,
    Outlined,
}

/// Renders a crisp, sharp-edged Google Material modal dialog card with soft scrim.
pub fn show_material_dialog(
    ctx: &Context,
    id_salt: &str,
    title: &str,
    accent: Color32,
    pal: &Palette,
    width: f32,
    add_contents: impl FnOnce(&mut Ui),
) {
    let screen = ctx.screen_rect();
    egui::Area::new(egui::Id::new(format!("{}_scrim", id_salt)))
        .order(egui::Order::Middle)
        .fixed_pos(screen.min)
        .interactable(true)
        .show(ctx, |ui| {
            let (rect, _) = ui.allocate_exact_size(screen.size(), egui::Sense::click());
            ui.painter().rect_filled(
                rect,
                Rounding::ZERO,
                Color32::from_black_alpha(if pal.classic { 155 } else { 100 }),
            );
        });

    egui::Area::new(egui::Id::new(id_salt))
        .anchor(Align2::CENTER_CENTER, Vec2::ZERO)
        .order(egui::Order::Foreground)
        .interactable(true)
        .show(ctx, |ui| {
            egui::Frame::none()
                .fill(pal.card_bg)
                .rounding(Rounding::ZERO)
                .stroke(Stroke::new(1.5_f32, pal.border))
                .shadow(egui::epaint::Shadow {
                    offset: Vec2::new(3.0, 5.0),
                    blur: 14.0,
                    spread: 0.0,
                    color: Color32::from_black_alpha(if pal.classic { 160 } else { 45 }),
                })
                .inner_margin(egui::Margin::symmetric(20.0, 16.0))
                .show(ui, |ui| {
                    ui.set_min_width(width - 40.0);
                    ui.set_max_width(width - 40.0);

                    // Top accent stripe + Header title
                    ui.horizontal(|ui| {
                        let (bar_rect, _) =
                            ui.allocate_exact_size(Vec2::new(4.0, 18.0), egui::Sense::hover());
                        ui.painter().rect_filled(bar_rect, Rounding::ZERO, accent);
                        ui.add_space(4.0);
                        ui.label(
                            RichText::new(title)
                                .font(theme::ui_font(theme::FONT_SIZE_TITLE))
                                .color(pal.text_primary)
                                .strong(),
                        );
                    });
                    ui.add_space(10.0);
                    add_contents(ui);
                });
        });
}

pub fn material_button(
    ui: &mut Ui,
    label: &str,
    style: ButtonStyle,
    focused: bool,
    pal: &Palette,
) -> Response {
    let (bg, fg, stroke) = match style {
        ButtonStyle::Primary => (
            pal.primary_btn_bg,
            pal.primary_btn_fg,
            if focused {
                Stroke::new(2.0_f32, theme::GOOGLE_YELLOW)
            } else {
                Stroke::new(1.0_f32, pal.primary_btn_bg)
            },
        ),
        ButtonStyle::Danger => (
            pal.danger_bg,
            pal.danger_fg,
            if focused {
                Stroke::new(2.0_f32, theme::GOOGLE_YELLOW)
            } else {
                Stroke::new(1.0_f32, pal.danger_bg)
            },
        ),
        ButtonStyle::Tonal => (
            if focused { pal.cursor_active_bg } else { pal.surface_chip },
            if focused { pal.cursor_active_fg } else { pal.text_primary },
            Stroke::new(
                if focused { 1.5_f32 } else { 1.0_f32 },
                if focused { pal.active_ring } else { pal.border },
            ),
        ),
        ButtonStyle::Outlined => (
            pal.card_bg,
            pal.text_primary,
            Stroke::new(
                if focused { 1.8_f32 } else { 1.0_f32 },
                if focused { pal.active_ring } else { pal.border },
            ),
        ),
    };

    let btn = egui::Button::new(
        RichText::new(label)
            .font(theme::ui_font(theme::FONT_SIZE_MAIN))
            .color(fg),
    )
    .fill(bg)
    .stroke(stroke)
    .rounding(Rounding::ZERO)
    .min_size(Vec2::new(86.0, 30.0));

    ui.add(btn)
}

/// Helper to draw a sharp keycap badge (e.g. `F5`).
pub fn draw_keycap(painter: &egui::Painter, rect: Rect, text: &str, bg: Color32, fg: Color32) {
    painter.rect_filled(rect, Rounding::ZERO, bg);
    painter.text(
        Pos2::new(rect.center().x, rect.center().y),
        Align2::CENTER_CENTER,
        text,
        theme::mono_font(11.0),
        fg,
    );
}
