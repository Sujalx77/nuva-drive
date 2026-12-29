use eframe::egui::{self, Color32, CornerRadius, Stroke, Vec2};

/// Dynamic palette. Cool graphite shell with a single copper accent.
#[derive(Clone, Copy)]
pub struct Palette {
    pub is_dark: bool,
    // Main canvas surfaces
    pub sidebar_bg: Color32,
    pub header_bg: Color32,
    pub canvas_bg: Color32,
    pub card_bg: Color32,
    pub card_hover_bg: Color32,
    pub input_bg: Color32,
    pub modal_bg: Color32,

    pub border_subtle: Color32,
    pub border_card: Color32,
    pub border_strong: Color32,

    pub text_primary: Color32,
    pub text_secondary: Color32,
    pub text_muted: Color32,

    pub accent: Color32,
    pub accent_hover: Color32,
    /// Secondary highlight used for gradient corners and glow accents.
    pub accent_secondary: Color32,
    pub accent_soft_bg: Color32,
    pub accent_soft_border: Color32,
    pub accent_text: Color32,

    pub success: Color32,
    pub star_gold: Color32,

    // Sidebar-specific (unified shell: same ramp as the main surface)
    pub sidebar_text_primary: Color32,
    pub sidebar_text_muted: Color32,
    pub sidebar_accent_text: Color32,
}

impl Palette {
    pub const CARD_RADIUS: f32 = 10.0;

    /// Light theme: warm stone canvas, rust accent.
    pub fn light_white() -> Self {
        Self {
            is_dark: false,
            sidebar_bg: Color32::from_rgb(247, 246, 243),
            header_bg: Color32::from_rgb(255, 255, 255),
            canvas_bg: Color32::from_rgb(247, 246, 243),
            card_bg: Color32::from_rgb(255, 255, 255),
            card_hover_bg: Color32::from_rgb(240, 239, 235),
            input_bg: Color32::from_rgb(255, 255, 255),
            modal_bg: Color32::from_rgb(255, 255, 255),

            border_subtle: Color32::from_rgb(227, 225, 220),
            border_card: Color32::from_rgb(216, 213, 206),
            border_strong: Color32::from_rgb(194, 190, 180),

            text_primary: Color32::from_rgb(26, 25, 22),
            text_secondary: Color32::from_rgb(90, 87, 80),
            text_muted: Color32::from_rgb(138, 134, 126),

            accent: Color32::from_rgb(181, 74, 43),
            accent_hover: Color32::from_rgb(154, 62, 36),
            accent_secondary: Color32::from_rgb(212, 160, 144),
            accent_soft_bg: Color32::from_rgb(245, 232, 228),
            accent_soft_border: Color32::from_rgb(224, 196, 188),
            accent_text: Color32::from_rgb(154, 62, 36),

            success: Color32::from_rgb(74, 122, 90),
            star_gold: Color32::from_rgb(168, 122, 42),

            sidebar_text_primary: Color32::from_rgb(26, 25, 22),
            sidebar_text_muted: Color32::from_rgb(138, 134, 126),
            sidebar_accent_text: Color32::from_rgb(181, 74, 43),
        }
    }

    /// Dark theme: cool graphite, copper accent.
    pub fn oled_black() -> Self {
        Self {
            is_dark: true,
            sidebar_bg: Color32::from_rgb(14, 15, 18),
            header_bg: Color32::from_rgb(18, 19, 23),
            canvas_bg: Color32::from_rgb(14, 15, 18),
            card_bg: Color32::from_rgb(22, 23, 28),
            card_hover_bg: Color32::from_rgb(30, 32, 38),
            input_bg: Color32::from_rgb(22, 23, 28),
            modal_bg: Color32::from_rgb(22, 23, 28),

            border_subtle: Color32::from_rgb(35, 37, 43),
            border_card: Color32::from_rgb(44, 46, 54),
            border_strong: Color32::from_rgb(58, 62, 72),

            text_primary: Color32::from_rgb(230, 231, 234),
            text_secondary: Color32::from_rgb(154, 157, 163),
            text_muted: Color32::from_rgb(94, 97, 104),

            accent: Color32::from_rgb(212, 112, 79),
            accent_hover: Color32::from_rgb(184, 90, 58),
            accent_secondary: Color32::from_rgb(232, 160, 128),
            accent_soft_bg: Color32::from_rgb(42, 31, 26),
            accent_soft_border: Color32::from_rgb(74, 50, 40),
            accent_text: Color32::from_rgb(232, 160, 128),

            success: Color32::from_rgb(107, 154, 122),
            star_gold: Color32::from_rgb(212, 160, 80),

            sidebar_text_primary: Color32::from_rgb(230, 231, 234),
            sidebar_text_muted: Color32::from_rgb(94, 97, 104),
            sidebar_accent_text: Color32::from_rgb(212, 112, 79),
        }
    }
}

pub fn apply_theme(ctx: &egui::Context, p: Palette) {
    let mut style = (*ctx.style()).clone();
    let mut visuals = if p.is_dark {
        egui::Visuals::dark()
    } else {
        egui::Visuals::light()
    };

    visuals.panel_fill = p.canvas_bg;
    visuals.window_fill = p.modal_bg;
    visuals.extreme_bg_color = p.input_bg;
    visuals.faint_bg_color = p.card_bg;
    visuals.window_stroke = Stroke::new(1.0, p.border_strong);
    visuals.window_corner_radius = CornerRadius::same(8);

    visuals.selection.bg_fill = p.accent_soft_bg;
    visuals.selection.stroke = Stroke::new(1.0, p.accent);

    visuals.widgets.noninteractive.bg_fill = p.canvas_bg;
    visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0, p.text_primary);
    visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0, p.border_subtle);

    visuals.widgets.inactive.bg_fill = p.card_bg;
    visuals.widgets.inactive.fg_stroke = Stroke::new(1.0, p.text_primary);
    visuals.widgets.inactive.bg_stroke = Stroke::new(1.0, p.border_card);
    visuals.widgets.inactive.corner_radius = CornerRadius::same(6);

    visuals.widgets.hovered.bg_fill = p.card_hover_bg;
    visuals.widgets.hovered.fg_stroke = Stroke::new(1.0, p.text_primary);
    visuals.widgets.hovered.bg_stroke = Stroke::new(1.0, p.border_strong);
    visuals.widgets.hovered.corner_radius = CornerRadius::same(6);

    visuals.widgets.active.bg_fill = p.accent_soft_bg;
    visuals.widgets.active.fg_stroke = Stroke::new(1.0, p.text_primary);
    visuals.widgets.active.bg_stroke = Stroke::new(1.0, p.accent);
    visuals.widgets.active.corner_radius = CornerRadius::same(6);

    style.visuals = visuals;
    style.spacing.item_spacing = Vec2::new(8.0, 6.0);
    style.spacing.scroll.bar_width = 6.0;
    style.spacing.scroll.floating = true;

    ctx.set_style(style);
}