use eframe::egui::{self, Color32, CornerRadius, Stroke, Vec2};

/// Dynamic palette supporting OLED Pure Black (default) and Clean White light theme.
#[derive(Clone, Copy)]
pub struct Palette {
    pub is_dark: bool,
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
    pub accent_soft_bg: Color32,
    pub accent_soft_border: Color32,
    pub accent_text: Color32,

    pub success: Color32,
    pub star_gold: Color32,
    #[allow(dead_code)]
    pub danger_text: Color32,
}

impl Palette {
    pub const SIDEBAR_WIDTH: f32 = 228.0;
    pub const HEADER_HEIGHT: f32 = 64.0;
    pub const CARD_RADIUS: f32 = 10.0;

    pub fn oled_black() -> Self {
        Self {
            is_dark: true,
            sidebar_bg: Color32::from_rgb(7, 9, 12),
            header_bg: Color32::from_rgb(5, 7, 9),
            canvas_bg: Color32::from_rgb(0, 0, 0),
            card_bg: Color32::from_rgb(12, 15, 20),
            card_hover_bg: Color32::from_rgb(19, 24, 31),
            input_bg: Color32::from_rgb(12, 15, 20),
            modal_bg: Color32::from_rgb(12, 16, 22),

            border_subtle: Color32::from_rgb(20, 25, 32),
            border_card: Color32::from_rgb(28, 34, 43),
            border_strong: Color32::from_rgb(44, 54, 68),

            text_primary: Color32::from_rgb(240, 244, 248),
            text_secondary: Color32::from_rgb(142, 152, 168),
            text_muted: Color32::from_rgb(92, 102, 118),

            accent: Color32::from_rgb(38, 152, 232),
            accent_hover: Color32::from_rgb(58, 168, 244),
            accent_soft_bg: Color32::from_rgb(13, 31, 46),
            accent_soft_border: Color32::from_rgb(26, 62, 92),
            accent_text: Color32::from_rgb(66, 174, 248),

            success: Color32::from_rgb(46, 204, 113),
            star_gold: Color32::from_rgb(245, 182, 42),
            danger_text: Color32::from_rgb(242, 102, 112),
        }
    }

    pub fn light_white() -> Self {
        Self {
            is_dark: false,
            sidebar_bg: Color32::from_rgb(246, 248, 251),
            header_bg: Color32::from_rgb(255, 255, 255),
            canvas_bg: Color32::from_rgb(255, 255, 255),
            card_bg: Color32::from_rgb(247, 249, 252),
            card_hover_bg: Color32::from_rgb(236, 241, 248),
            input_bg: Color32::from_rgb(244, 246, 250),
            modal_bg: Color32::from_rgb(255, 255, 255),

            border_subtle: Color32::from_rgb(228, 233, 240),
            border_card: Color32::from_rgb(214, 222, 232),
            border_strong: Color32::from_rgb(184, 196, 212),

            text_primary: Color32::from_rgb(16, 22, 32),
            text_secondary: Color32::from_rgb(72, 84, 102),
            text_muted: Color32::from_rgb(118, 130, 148),

            accent: Color32::from_rgb(24, 132, 220),
            accent_hover: Color32::from_rgb(16, 114, 198),
            accent_soft_bg: Color32::from_rgb(226, 240, 254),
            accent_soft_border: Color32::from_rgb(168, 208, 246),
            accent_text: Color32::from_rgb(18, 112, 196),

            success: Color32::from_rgb(22, 163, 74),
            star_gold: Color32::from_rgb(217, 144, 16),
            danger_text: Color32::from_rgb(210, 54, 68),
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
    visuals.window_corner_radius = CornerRadius::same(10);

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
    style.spacing.scroll.bar_width = 5.0;
    style.spacing.scroll.floating = true;

    ctx.set_style(style);
}
