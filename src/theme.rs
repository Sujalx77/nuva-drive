use eframe::egui::{self, Color32, CornerRadius, Stroke, Vec2};

/// Harmonious typographic scale for clear visual hierarchy.
pub struct TypeScale;

#[allow(dead_code)]
impl TypeScale {
    pub const DISPLAY: f32 = 28.0; // Page title (My Storage, Starred, etc.)
    pub const BRAND: f32 = 27.0;   // Sidebar "nuva" wordmark
    pub const HEADING: f32 = 20.0; // Empty state / modal hero headings
    pub const SUBHEAD: f32 = 13.5; // Card titles / primary labels
    pub const BODY: f32 = 12.5;    // Default readable UI text
    pub const LABEL: f32 = 11.5;   // Pills, buttons, toolbar items
    pub const CAPTION: f32 = 10.5; // File metadata, counts, timestamps
    pub const MICRO: f32 = 9.5;    // Tracked uppercase eyebrows & badges
}

/// 12-column responsive layout grid calculator so folders, files,
/// and full-span sections align to the exact same vertical rhythm.
pub struct Grid12 {
    pub avail_w: f32,
    pub gap: f32,
}

impl Grid12 {
    pub fn new(avail_w: f32, gap: f32) -> Self {
        Self {
            avail_w: avail_w.max(240.0),
            gap,
        }
    }

    /// Number of columns each card spans (3 => 4 cards/row, 4 => 3 cards/row, 6 => 2 cards/row).
    pub fn card_span(&self) -> usize {
        if self.avail_w >= 960.0 {
            3
        } else if self.avail_w >= 680.0 {
            4
        } else {
            6
        }
    }

    pub fn cards_per_row(&self) -> usize {
        12 / self.card_span()
    }

    pub fn span_width(&self, cols: usize) -> f32 {
        let single_col = (self.avail_w - self.gap * 11.0) / 12.0;
        (single_col * cols as f32 + self.gap * (cols.saturating_sub(1)) as f32).max(120.0)
    }
}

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

    /// Relay editorial theme: #16231f dark-forest sidebar, warm cream canvas, coral-orange accent.
    pub fn light_white() -> Self {
        Self {
            is_dark: false,
            sidebar_bg: Color32::from_rgb(22, 35, 31), // #16231f
            header_bg: Color32::from_rgb(246, 242, 235),
            canvas_bg: Color32::from_rgb(246, 242, 235), // warm cream
            card_bg: Color32::from_rgb(255, 255, 255),
            card_hover_bg: Color32::from_rgb(249, 246, 240),
            input_bg: Color32::from_rgb(255, 255, 255),
            modal_bg: Color32::from_rgb(255, 255, 255),

            border_subtle: Color32::from_rgb(232, 224, 213),
            border_card: Color32::from_rgb(226, 218, 206),
            border_strong: Color32::from_rgb(206, 196, 182),

            text_primary: Color32::from_rgb(22, 35, 31), // #16231f
            text_secondary: Color32::from_rgb(104, 98, 90),
            text_muted: Color32::from_rgb(148, 140, 130),

            accent: Color32::from_rgb(241, 115, 71), // #F17347 coral-orange
            accent_hover: Color32::from_rgb(226, 98, 54),
            accent_secondary: Color32::from_rgb(248, 168, 138),
            accent_soft_bg: Color32::from_rgb(253, 236, 228),
            accent_soft_border: Color32::from_rgb(244, 204, 186),
            accent_text: Color32::from_rgb(214, 88, 44),

            success: Color32::from_rgb(46, 160, 108),
            star_gold: Color32::from_rgb(228, 152, 32),

            sidebar_text_primary: Color32::from_rgb(244, 241, 235),
            sidebar_text_muted: Color32::from_rgb(138, 154, 148),
            sidebar_accent_text: Color32::from_rgb(241, 115, 71),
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