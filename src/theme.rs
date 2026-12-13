use crate::fs::entry::{FileEntry, FileKind};
use egui::{
    Color32, FontData, FontDefinitions, FontFamily, FontId, Painter, Pos2, Rect, Rounding, Stroke,
    TextStyle, Vec2, Visuals,
};

// Signature Google Brand Accent Colors (Sharp Material Design)
pub const GOOGLE_BLUE: Color32 = Color32::from_rgb(0x1A, 0x73, 0xE8);
pub const GOOGLE_BLUE_LIGHT: Color32 = Color32::from_rgb(0x42, 0x85, 0xF4);
pub const GOOGLE_RED: Color32 = Color32::from_rgb(0xEA, 0x43, 0x35);
pub const GOOGLE_YELLOW: Color32 = Color32::from_rgb(0xFB, 0xBC, 0x04);
pub const GOOGLE_AMBER: Color32 = Color32::from_rgb(0xF9, 0xAB, 0x00);
pub const GOOGLE_GREEN: Color32 = Color32::from_rgb(0x34, 0xA8, 0x53);
pub const GOOGLE_PURPLE: Color32 = Color32::from_rgb(0xA1, 0x42, 0xF4);
pub const GOOGLE_TEAL: Color32 = Color32::from_rgb(0x00, 0x96, 0x88);

pub const FONT_SIZE_TITLE: f32 = 16.0;
pub const FONT_SIZE_MAIN: f32 = 14.0;
pub const FONT_SIZE_SMALL: f32 = 12.5;
pub const ROW_HEIGHT: f32 = 26.0;

#[derive(Debug, Clone, Copy)]
pub struct Palette {
    pub dark: bool,
    pub canvas_bg: Color32,
    pub card_bg: Color32,
    pub surface_alt: Color32,
    pub surface_chip: Color32,
    pub border: Color32,
    pub divider: Color32,
    pub active_ring: Color32,
    pub text_primary: Color32,
    pub text_secondary: Color32,
    pub text_muted: Color32,
    pub cursor_active_bg: Color32,
    pub cursor_active_fg: Color32,
    pub cursor_inactive_bg: Color32,
    pub row_hover_bg: Color32,
    pub selected_bg: Color32,
    pub selected_accent: Color32,
    pub primary_btn_bg: Color32,
    pub primary_btn_fg: Color32,
    pub danger_bg: Color32,
    pub danger_tint: Color32,
    pub danger_fg: Color32,
    pub toast_bg: Color32,
    pub toast_fg: Color32,
    pub search_match_bg: Color32,
}

impl Palette {
    pub fn for_mode(dark: bool) -> Self {
        if dark {
            Self {
                dark: true,
                canvas_bg: Color32::from_rgb(0x13, 0x13, 0x14),
                card_bg: Color32::from_rgb(0x1E, 0x1F, 0x20),
                surface_alt: Color32::from_rgb(0x28, 0x2A, 0x2C),
                surface_chip: Color32::from_rgb(0x2B, 0x2D, 0x30),
                border: Color32::from_rgb(0x3C, 0x40, 0x43),
                divider: Color32::from_rgb(0x2E, 0x30, 0x33),
                active_ring: Color32::from_rgb(0x8A, 0xB4, 0xF8),
                text_primary: Color32::from_rgb(0xE8, 0xEA, 0xED),
                text_secondary: Color32::from_rgb(0x9A, 0xA0, 0xA6),
                text_muted: Color32::from_rgb(0x70, 0x75, 0x7A),
                cursor_active_bg: Color32::from_rgb(0x00, 0x4A, 0x77),
                cursor_active_fg: Color32::from_rgb(0xC2, 0xE7, 0xFF),
                cursor_inactive_bg: Color32::from_rgb(0x2A, 0x2D, 0x32),
                row_hover_bg: Color32::from_rgb(0x26, 0x28, 0x2B),
                selected_bg: Color32::from_rgb(0x3A, 0x2E, 0x14),
                selected_accent: Color32::from_rgb(0xFD, 0xD6, 0x63),
                primary_btn_bg: Color32::from_rgb(0x8A, 0xB4, 0xF8),
                primary_btn_fg: Color32::from_rgb(0x06, 0x2E, 0x6F),
                danger_bg: Color32::from_rgb(0xF2, 0x8B, 0x82),
                danger_tint: Color32::from_rgb(0x41, 0x1B, 0x1A),
                danger_fg: Color32::from_rgb(0x5C, 0x10, 0x0D),
                toast_bg: Color32::from_rgb(0xE8, 0xEA, 0xED),
                toast_fg: Color32::from_rgb(0x1F, 0x1F, 0x1F),
                search_match_bg: Color32::from_rgb(0x5A, 0x45, 0x10),
            }
        } else {
            Self {
                dark: false,
                canvas_bg: Color32::from_rgb(0xF0, 0xF4, 0xF9),
                card_bg: Color32::from_rgb(0xFF, 0xFF, 0xFF),
                surface_alt: Color32::from_rgb(0xF8, 0xFA, 0xFD),
                surface_chip: Color32::from_rgb(0xE9, 0xEE, 0xF6),
                border: Color32::from_rgb(0xC8, 0xD0, 0xDC),
                divider: Color32::from_rgb(0xE3, 0xE8, 0xEF),
                active_ring: GOOGLE_BLUE,
                text_primary: Color32::from_rgb(0x1F, 0x1F, 0x1F),
                text_secondary: Color32::from_rgb(0x5F, 0x63, 0x68),
                text_muted: Color32::from_rgb(0x8A, 0x90, 0x99),
                cursor_active_bg: Color32::from_rgb(0xD3, 0xE3, 0xFD),
                cursor_active_fg: Color32::from_rgb(0x04, 0x1E, 0x49),
                cursor_inactive_bg: Color32::from_rgb(0xEC, 0xF0, 0xF6),
                row_hover_bg: Color32::from_rgb(0xF3, 0xF6, 0xFC),
                selected_bg: Color32::from_rgb(0xFE, 0xF7, 0xE0),
                selected_accent: Color32::from_rgb(0xE3, 0x74, 0x00),
                primary_btn_bg: GOOGLE_BLUE,
                primary_btn_fg: Color32::WHITE,
                danger_bg: GOOGLE_RED,
                danger_tint: Color32::from_rgb(0xFC, 0xE8, 0xE6),
                danger_fg: Color32::WHITE,
                toast_bg: Color32::from_rgb(0x20, 0x21, 0x24),
                toast_fg: Color32::WHITE,
                search_match_bg: Color32::from_rgb(0xFE, 0xEF, 0xC3),
            }
        }
    }
}

pub fn ui_font(size: f32) -> FontId {
    FontId::new(size, FontFamily::Proportional)
}

pub fn mono_font(size: f32) -> FontId {
    FontId::new(size, FontFamily::Monospace)
}

/// Fast font installation: loads static Windows system fonts (`segoeui.ttf` + `consola.ttf`)
/// and drops redundant heavy bundled fonts so startup is near-instant.
pub fn install_fonts(ctx: &egui::Context) {
    let mut fonts = FontDefinitions::default();

    let mut loaded_ui = false;
    for (name, path) in [
        ("segoe_ui", r"C:\Windows\Fonts\segoeui.ttf"),
        ("arial", r"C:\Windows\Fonts\arial.ttf"),
    ] {
        if let Ok(bytes) = std::fs::read(path) {
            fonts
                .font_data
                .insert(name.to_owned(), FontData::from_owned(bytes));
            fonts
                .families
                .insert(FontFamily::Proportional, vec![name.to_owned()]);
            loaded_ui = true;
            break;
        }
    }

    let mut loaded_mono = false;
    // Prefer lightweight static Consolas over large variable CascadiaMono for fast startup
    for (name, path) in [
        ("consolas", r"C:\Windows\Fonts\consola.ttf"),
        ("cascadia_mono", r"C:\Windows\Fonts\CascadiaMono.ttf"),
    ] {
        if let Ok(bytes) = std::fs::read(path) {
            fonts
                .font_data
                .insert(name.to_owned(), FontData::from_owned(bytes));
            fonts
                .families
                .insert(FontFamily::Monospace, vec![name.to_owned()]);
            loaded_mono = true;
            break;
        }
    }

    // Remove unused heavy bundled fonts to avoid parsing them into the atlas on startup
    if loaded_ui {
        fonts.font_data.remove("Ubuntu-Light");
        fonts.font_data.remove("NotoEmoji-Regular");
    }
    if loaded_mono {
        fonts.font_data.remove("Hack");
    }

    ctx.set_fonts(fonts);
}

pub fn apply_google_theme(ctx: &egui::Context, dark: bool) {
    let p = Palette::for_mode(dark);

    let mut style = (*ctx.style()).clone();
    style.text_styles = [
        (TextStyle::Heading, ui_font(FONT_SIZE_TITLE)),
        (TextStyle::Body, ui_font(FONT_SIZE_MAIN)),
        (TextStyle::Monospace, mono_font(FONT_SIZE_SMALL)),
        (TextStyle::Button, ui_font(FONT_SIZE_MAIN)),
        (TextStyle::Small, ui_font(FONT_SIZE_SMALL)),
    ]
    .into();

    style.spacing.item_spacing = egui::vec2(6.0, 4.0);
    style.spacing.window_margin = egui::Margin::same(0.0);
    style.spacing.button_padding = egui::vec2(10.0, 5.0);
    style.spacing.scroll.bar_width = 8.0;
    style.spacing.scroll.floating = false;

    let mut visuals = if dark { Visuals::dark() } else { Visuals::light() };
    visuals.panel_fill = p.canvas_bg;
    visuals.window_fill = p.card_bg;
    visuals.extreme_bg_color = p.surface_alt;
    visuals.faint_bg_color = p.surface_chip;

    // Sharp edges everywhere (no rounding)
    visuals.window_rounding = Rounding::ZERO;
    visuals.menu_rounding = Rounding::ZERO;
    visuals.window_stroke = Stroke::new(1.0_f32, p.border);
    visuals.selection.bg_fill = p.cursor_active_bg;
    visuals.selection.stroke = Stroke::new(1.0_f32, p.active_ring);
    visuals.popup_shadow = egui::epaint::Shadow {
        offset: Vec2::new(2.0, 3.0),
        blur: 8.0,
        spread: 0.0,
        color: Color32::from_black_alpha(if dark { 110 } else { 32 }),
    };
    visuals.window_shadow = visuals.popup_shadow;

    visuals.widgets.noninteractive.rounding = Rounding::ZERO;
    visuals.widgets.inactive.rounding = Rounding::ZERO;
    visuals.widgets.hovered.rounding = Rounding::ZERO;
    visuals.widgets.active.rounding = Rounding::ZERO;
    visuals.widgets.open.rounding = Rounding::ZERO;

    visuals.widgets.noninteractive.bg_fill = p.card_bg;
    visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0_f32, p.text_primary);
    visuals.widgets.inactive.bg_fill = p.surface_chip;
    visuals.widgets.inactive.weak_bg_fill = p.surface_chip;
    visuals.widgets.inactive.fg_stroke = Stroke::new(1.0_f32, p.text_primary);
    visuals.widgets.hovered.bg_fill = p.cursor_active_bg;
    visuals.widgets.hovered.weak_bg_fill = p.cursor_active_bg;
    visuals.widgets.hovered.fg_stroke = Stroke::new(1.0_f32, p.cursor_active_fg);
    visuals.widgets.active.bg_fill = p.primary_btn_bg;
    visuals.widgets.active.weak_bg_fill = p.primary_btn_bg;
    visuals.widgets.active.fg_stroke = Stroke::new(1.0_f32, p.primary_btn_fg);
    visuals.widgets.open.bg_fill = p.cursor_active_bg;
    visuals.widgets.open.weak_bg_fill = p.cursor_active_bg;
    visuals.widgets.open.fg_stroke = Stroke::new(1.0_f32, p.cursor_active_fg);

    style.visuals = visuals;
    ctx.set_style(style);
}

/// Draws a sharp, colorful Google-style vector file/folder icon inside `rect`.
pub fn draw_entry_icon(painter: &Painter, rect: Rect, entry: &FileEntry, pal: &Palette) {
    let c = rect.center();
    let dim = entry.is_hidden || entry.is_system;
    let alpha = |col: Color32| {
        if dim {
            Color32::from_rgba_unmultiplied(col.r(), col.g(), col.b(), 145)
        } else {
            col
        }
    };

    match entry.kind {
        FileKind::ParentDir => {
            let bg = if pal.dark {
                Color32::from_rgb(0x28, 0x35, 0x48)
            } else {
                Color32::from_rgb(0xE8, 0xF0, 0xFE)
            };
            let box_r = Rect::from_center_size(c, Vec2::splat(16.0));
            painter.rect_filled(box_r, Rounding::ZERO, bg);
            let arrow_col = if pal.dark { pal.active_ring } else { GOOGLE_BLUE };
            let st = Stroke::new(1.8_f32, arrow_col);
            painter.line_segment([Pos2::new(c.x, c.y + 4.0), Pos2::new(c.x, c.y - 4.0)], st);
            painter.line_segment([Pos2::new(c.x - 3.5, c.y - 0.5), Pos2::new(c.x, c.y - 4.0)], st);
            painter.line_segment([Pos2::new(c.x + 3.5, c.y - 0.5), Pos2::new(c.x, c.y - 4.0)], st);
        }
        FileKind::Directory => {
            let body_col = alpha(GOOGLE_AMBER);
            let tab_col = alpha(Color32::from_rgb(0xE3, 0x91, 0x00));
            let tab = Rect::from_min_size(Pos2::new(c.x - 8.5, c.y - 6.5), Vec2::new(7.5, 3.5));
            let body = Rect::from_min_size(Pos2::new(c.x - 8.5, c.y - 3.5), Vec2::new(17.0, 11.0));
            painter.rect_filled(tab, Rounding::ZERO, tab_col);
            painter.rect_filled(body, Rounding::ZERO, body_col);
        }
        _ => {
            let accent = alpha(file_accent_color(entry));
            let page = Rect::from_min_size(Pos2::new(c.x - 6.5, c.y - 8.0), Vec2::new(13.0, 16.0));
            let page_bg = if pal.dark {
                Color32::from_rgb(0x32, 0x35, 0x3A)
            } else {
                Color32::WHITE
            };
            painter.rect_filled(page, Rounding::ZERO, page_bg);
            painter.rect_stroke(page, Rounding::ZERO, Stroke::new(1.3_f32, accent));

            let badge = Rect::from_min_size(Pos2::new(page.left() + 2.0, page.top() + 2.5), Vec2::new(9.0, 3.0));
            painter.rect_filled(badge, Rounding::ZERO, accent);

            let line_col = if pal.dark {
                Color32::from_rgb(0x88, 0x8E, 0x96)
            } else {
                Color32::from_rgb(0xBD, 0xC1, 0xC6)
            };
            painter.line_segment(
                [Pos2::new(page.left() + 2.5, c.y + 1.0), Pos2::new(page.right() - 2.5, c.y + 1.0)],
                Stroke::new(1.2_f32, line_col),
            );
            painter.line_segment(
                [Pos2::new(page.left() + 2.5, c.y + 4.2), Pos2::new(page.right() - 4.5, c.y + 4.2)],
                Stroke::new(1.2_f32, line_col),
            );
        }
    }
}

pub fn file_accent_color(entry: &FileEntry) -> Color32 {
    match entry.kind {
        FileKind::Executable => GOOGLE_GREEN,
        FileKind::Archive => GOOGLE_PURPLE,
        _ => match entry.extension.as_str() {
            "pdf" | "mp4" | "mkv" | "mov" | "avi" | "mp3" | "wav" | "flac" => GOOGLE_RED,
            "png" | "jpg" | "jpeg" | "gif" | "webp" | "svg" | "bmp" | "ico" => GOOGLE_TEAL,
            "rs" | "ts" | "tsx" | "js" | "py" | "go" | "c" | "cpp" | "h" | "java" | "json"
            | "toml" | "yaml" | "yml" | "md" | "html" | "css" => GOOGLE_BLUE_LIGHT,
            "xls" | "xlsx" | "csv" => GOOGLE_GREEN,
            "ppt" | "pptx" => GOOGLE_AMBER,
            _ => Color32::from_rgb(0x78, 0x82, 0x8E),
        },
    }
}

// ── Top Bar Vector Icons (Material Symbols Style) ───────────────────────────

/// Swap left <-> right double arrows
pub fn draw_icon_swap(painter: &Painter, rect: Rect, color: Color32) {
    let c = rect.center();
    let st = Stroke::new(1.6_f32, color);
    // Top arrow pointing right
    let y1 = c.y - 3.2;
    painter.line_segment([Pos2::new(c.x - 6.0, y1), Pos2::new(c.x + 6.0, y1)], st);
    painter.line_segment([Pos2::new(c.x + 2.8, y1 - 2.8), Pos2::new(c.x + 6.0, y1)], st);
    painter.line_segment([Pos2::new(c.x + 2.8, y1 + 2.8), Pos2::new(c.x + 6.0, y1)], st);
    // Bottom arrow pointing left
    let y2 = c.y + 3.2;
    painter.line_segment([Pos2::new(c.x + 6.0, y2), Pos2::new(c.x - 6.0, y2)], st);
    painter.line_segment([Pos2::new(c.x - 2.8, y2 - 2.8), Pos2::new(c.x - 6.0, y2)], st);
    painter.line_segment([Pos2::new(c.x - 2.8, y2 + 2.8), Pos2::new(c.x - 6.0, y2)], st);
}

/// Refresh circular arrow
pub fn draw_icon_refresh(painter: &Painter, rect: Rect, color: Color32) {
    let c = rect.center();
    let r = 5.8_f32;
    let st = Stroke::new(1.6_f32, color);
    let steps = 16;
    let start_angle = -0.35_f32;
    let end_angle = std::f32::consts::TAU - 1.15;
    let mut pts = Vec::with_capacity(steps + 1);
    for i in 0..=steps {
        let t = i as f32 / steps as f32;
        let a = start_angle + t * (end_angle - start_angle);
        pts.push(Pos2::new(c.x + r * a.cos(), c.y + r * a.sin()));
    }
    painter.add(egui::Shape::line(pts, st));
    // Arrowhead at top-right
    let tip = Pos2::new(c.x + r * start_angle.cos(), c.y + r * start_angle.sin());
    painter.line_segment([tip, Pos2::new(tip.x - 4.0, tip.y - 0.5)], st);
    painter.line_segment([tip, Pos2::new(tip.x + 0.5, tip.y - 4.0)], st);
}

/// Eye icon for Hidden Files (with slash when hidden files are off)
pub fn draw_icon_eye(painter: &Painter, rect: Rect, color: Color32, showing_hidden: bool) {
    let c = rect.center();
    let st = Stroke::new(1.5_f32, color);
    // Upper & lower eye arcs
    let top_pts = vec![
        Pos2::new(c.x - 7.0, c.y),
        Pos2::new(c.x - 3.5, c.y - 4.0),
        Pos2::new(c.x, c.y - 4.8),
        Pos2::new(c.x + 3.5, c.y - 4.0),
        Pos2::new(c.x + 7.0, c.y),
    ];
    let bot_pts = vec![
        Pos2::new(c.x - 7.0, c.y),
        Pos2::new(c.x - 3.5, c.y + 4.0),
        Pos2::new(c.x, c.y + 4.8),
        Pos2::new(c.x + 3.5, c.y + 4.0),
        Pos2::new(c.x + 7.0, c.y),
    ];
    painter.add(egui::Shape::line(top_pts, st));
    painter.add(egui::Shape::line(bot_pts, st));
    painter.circle_filled(c, 2.2, color);

    if !showing_hidden {
        painter.line_segment(
            [Pos2::new(c.x - 6.0, c.y + 6.0), Pos2::new(c.x + 6.0, c.y - 6.0)],
            Stroke::new(1.7_f32, color),
        );
    }
}

/// Sun (for switching to Light) or Moon (for switching to Dark)
pub fn draw_icon_theme(
    painter: &Painter,
    rect: Rect,
    color: Color32,
    bg: Color32,
    is_dark_now: bool,
) {
    let c = rect.center();
    let st = Stroke::new(1.5_f32, color);
    if is_dark_now {
        // Draw Sun (click to go Light)
        painter.circle_stroke(c, 3.5, st);
        for i in 0..8 {
            let a = i as f32 * std::f32::consts::FRAC_PI_4;
            let p1 = Pos2::new(c.x + 5.2 * a.cos(), c.y + 5.2 * a.sin());
            let p2 = Pos2::new(c.x + 7.4 * a.cos(), c.y + 7.4 * a.sin());
            painter.line_segment([p1, p2], st);
        }
    } else {
        // Draw Crescent Moon (click to go Dark) matching exact button bg
        painter.circle_filled(c, 5.8, color);
        let cutout = Pos2::new(c.x + 3.0, c.y - 2.0);
        painter.circle_filled(cutout, 4.9, bg);
    }
}

/// Help `?` icon inside sharp square outline
pub fn draw_icon_help(painter: &Painter, rect: Rect, color: Color32) {
    let c = rect.center();
    painter.text(
        c,
        egui::Align2::CENTER_CENTER,
        "?",
        ui_font(15.0),
        color,
    );
}

/// Server / SFTP stack icon (2 stacked horizontal server bars + status dots)
pub fn draw_icon_sftp(painter: &Painter, rect: Rect, color: Color32) {
    let c = rect.center();
    let st = Stroke::new(1.4_f32, color);
    let top = Rect::from_center_size(Pos2::new(c.x, c.y - 3.6), Vec2::new(13.0, 5.0));
    let bot = Rect::from_center_size(Pos2::new(c.x, c.y + 3.6), Vec2::new(13.0, 5.0));
    painter.rect_stroke(top, Rounding::ZERO, st);
    painter.rect_stroke(bot, Rounding::ZERO, st);
    painter.rect_filled(
        Rect::from_center_size(Pos2::new(top.left() + 3.0, top.center().y), Vec2::splat(2.0)),
        Rounding::ZERO,
        GOOGLE_GREEN,
    );
    painter.rect_filled(
        Rect::from_center_size(Pos2::new(bot.left() + 3.0, bot.center().y), Vec2::splat(2.0)),
        Rounding::ZERO,
        GOOGLE_BLUE_LIGHT,
    );
}
