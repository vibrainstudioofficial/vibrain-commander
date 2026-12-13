use crate::action::Action;
use crate::theme::{self, Palette};
use crate::ui::draw_keycap;
use egui::{Align2, Color32, Context, Pos2, Rect, Rounding, Sense, Stroke, TopBottomPanel, Vec2};

#[derive(Clone, Copy)]
enum DockTint {
    Neutral,
    Blue,
    Green,
    Red,
}

struct DockSpec {
    key: &'static str,
    label: &'static str,
    tint: DockTint,
    action: fn() -> Action,
}

const DOCK_ITEMS: &[DockSpec] = &[
    DockSpec { key: "F1", label: "Help", tint: DockTint::Neutral, action: || Action::OpenHelp },
    DockSpec { key: "F2", label: "Menu", tint: DockTint::Neutral, action: || Action::OpenUserMenu },
    DockSpec { key: "F3", label: "View", tint: DockTint::Neutral, action: || Action::ViewCurrentFile },
    DockSpec { key: "F4", label: "Edit", tint: DockTint::Neutral, action: || Action::EditCurrentFile },
    DockSpec { key: "F5", label: "Copy", tint: DockTint::Blue, action: || Action::OpenCopyDialog },
    DockSpec { key: "F6", label: "Move", tint: DockTint::Blue, action: || Action::OpenMoveDialog },
    DockSpec { key: "F7", label: "New Dir", tint: DockTint::Green, action: || Action::OpenMkDirDialog },
    DockSpec {
        key: "F8",
        label: "Delete",
        tint: DockTint::Red,
        action: || Action::OpenDeleteDialog { permanent: false },
    },
    DockSpec { key: "F9", label: "Actions", tint: DockTint::Neutral, action: || Action::ToggleMenuBarFocus },
    DockSpec { key: "F10", label: "Quit", tint: DockTint::Neutral, action: || Action::RequestQuit },
];

pub fn show_fkey_bar(ctx: &Context, pal: &Palette, actions: &mut Vec<Action>) {
    TopBottomPanel::bottom("google_action_dock")
        .exact_height(42.0)
        .frame(
            egui::Frame::none()
                .fill(pal.canvas_bg)
                .inner_margin(egui::Margin::symmetric(10.0, 5.0)),
        )
        .show(ctx, |ui| {
            let full = ui.available_rect_before_wrap();
            let gap = 6.0;
            let count = DOCK_ITEMS.len() as f32;
            let slot_w = (full.width() - gap * (count - 1.0)) / count;

            for (idx, item) in DOCK_ITEMS.iter().enumerate() {
                let left = full.left() + idx as f32 * (slot_w + gap);
                let rect = Rect::from_min_size(
                    Pos2::new(left, full.top()),
                    Vec2::new(slot_w, full.height()),
                );
                let resp = ui.interact(rect, ui.id().with(("dock", idx)), Sense::click());

                let (bg, key_bg, key_fg, lbl_fg, border) = dock_colors(item.tint, resp.hovered(), pal);

                ui.painter().rect_filled(rect, Rounding::ZERO, bg);
                ui.painter()
                    .rect_stroke(rect, Rounding::ZERO, Stroke::new(1.0_f32, border));

                let key_w = if item.key.len() > 2 { 28.0 } else { 24.0 };
                let key_rect = Rect::from_min_size(
                    Pos2::new(rect.left() + 6.0, rect.center().y - 9.0),
                    Vec2::new(key_w, 18.0),
                );
                draw_keycap(ui.painter(), key_rect, item.key, key_bg, key_fg);

                ui.painter().text(
                    Pos2::new(key_rect.right() + 6.0, rect.center().y),
                    Align2::LEFT_CENTER,
                    item.label,
                    theme::ui_font(13.0),
                    lbl_fg,
                );

                if resp.clicked() {
                    actions.push((item.action)());
                }
            }
        });
}

fn dock_colors(
    tint: DockTint,
    hovered: bool,
    pal: &Palette,
) -> (Color32, Color32, Color32, Color32, Color32) {
    if pal.classic {
        // Authentic Classic Norton Commander Function Key Bar: Black keycap + Cyan label
        match tint {
            DockTint::Red => {
                let bg = if hovered {
                    Color32::from_rgb(0xCC, 0x22, 0x22)
                } else {
                    theme::NC_RED
                };
                (bg, Color32::BLACK, theme::NC_YELLOW, Color32::WHITE, theme::NC_YELLOW)
            }
            DockTint::Green => {
                let bg = if hovered { theme::NC_CYAN_BRIGHT } else { theme::NC_CYAN };
                (bg, Color32::BLACK, Color32::from_rgb(0x55, 0xFF, 0x55), Color32::BLACK, theme::NC_CYAN_BRIGHT)
            }
            DockTint::Blue | DockTint::Neutral => {
                let bg = if hovered { theme::NC_CYAN_BRIGHT } else { theme::NC_CYAN };
                (bg, Color32::BLACK, Color32::WHITE, Color32::BLACK, theme::NC_CYAN_BRIGHT)
            }
        }
    } else {
        match tint {
            DockTint::Blue => {
                let bg = if hovered {
                    Color32::from_rgb(0xC2, 0xDA, 0xFC)
                } else {
                    Color32::from_rgb(0xE8, 0xF0, 0xFE)
                };
                (bg, theme::GOOGLE_BLUE, Color32::WHITE, Color32::from_rgb(0x17, 0x4E, 0xA6), Color32::from_rgb(0xC6, 0xDA, 0xFC))
            }
            DockTint::Green => {
                let bg = if hovered {
                    Color32::from_rgb(0xCE, 0xEA, 0xD6)
                } else {
                    Color32::from_rgb(0xE6, 0xF4, 0xEA)
                };
                (bg, theme::GOOGLE_GREEN, Color32::WHITE, Color32::from_rgb(0x13, 0x73, 0x33), Color32::from_rgb(0xC4, 0xE6, 0xCE))
            }
            DockTint::Red => {
                let bg = if hovered {
                    Color32::from_rgb(0xFA, 0xD2, 0xCF)
                } else {
                    Color32::from_rgb(0xFC, 0xE8, 0xE6)
                };
                (bg, theme::GOOGLE_RED, Color32::WHITE, Color32::from_rgb(0xB3, 0x26, 0x1E), Color32::from_rgb(0xF6, 0xC8, 0xC4))
            }
            DockTint::Neutral => {
                let bg = if hovered { pal.surface_chip } else { pal.card_bg };
                (bg, pal.surface_chip, pal.text_secondary, pal.text_primary, pal.border)
            }
        }
    }
}
