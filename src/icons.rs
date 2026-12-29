use egui::{Color32, Painter, Pos2, Rect, Stroke, Vec2};

/// Crisp vector icons drawn directly via egui Painter (no external font/SVG deps).

pub fn draw_nuva_logo(painter: &Painter, rect: Rect) {
    painter.rect_filled(rect, 7.0, Color32::from_rgb(38, 152, 232));
    let c = rect.center();
    let s = rect.width() * 0.28;
    // Clean Telegram paper-plane icon pointing upper-right
    let pts = vec![
        Pos2::new(c.x - s * 1.15, c.y + s * 0.05),
        Pos2::new(c.x + s * 1.05, c.y - s * 0.92),
        Pos2::new(c.x + s * 0.55, c.y + s * 1.05),
        Pos2::new(c.x - s * 0.08, c.y + s * 0.42),
    ];
    painter.add(egui::Shape::convex_polygon(pts, Color32::WHITE, Stroke::NONE));
    // Inner fold shadow
    let fold = vec![
        Pos2::new(c.x - s * 0.16, c.y + s * 0.36),
        Pos2::new(c.x + s * 0.95, c.y - s * 0.80),
        Pos2::new(c.x - s * 0.42, c.y + s * 0.18),
    ];
    painter.add(egui::Shape::convex_polygon(
        fold,
        Color32::from_rgb(206, 234, 255),
        Stroke::NONE,
    ));
}

pub fn draw_folder_outline(painter: &Painter, center: Pos2, size: f32, color: Color32) {
    let w = size;
    let h = size * 0.76;
    let l = center.x - w * 0.5;
    let t = center.y - h * 0.5;
    let pts = vec![
        Pos2::new(l, t + h * 0.1),
        Pos2::new(l + w * 0.38, t + h * 0.1),
        Pos2::new(l + w * 0.5, t + h * 0.28),
        Pos2::new(l + w, t + h * 0.28),
        Pos2::new(l + w, t + h),
        Pos2::new(l, t + h),
    ];
    painter.add(egui::Shape::closed_line(pts, Stroke::new(1.3, color)));
}

pub fn draw_trash(painter: &Painter, center: Pos2, size: f32, color: Color32) {
    let w = size * 0.68;
    let h = size * 0.78;
    let l = center.x - w * 0.5;
    let t = center.y - h * 0.5;
    let stroke = Stroke::new(1.25, color);
    painter.line_segment([Pos2::new(l - 2.0, t + 2.0), Pos2::new(l + w + 2.0, t + 2.0)], stroke);
    painter.line_segment(
        [Pos2::new(center.x - 2.5, t - 1.0), Pos2::new(center.x + 2.5, t - 1.0)],
        stroke,
    );
    painter.rect_stroke(
        Rect::from_min_max(Pos2::new(l + 1.0, t + 4.0), Pos2::new(l + w - 1.0, t + h)),
        1.5,
        stroke,
        egui::StrokeKind::Inside,
    );
}

pub fn draw_folder_filled(painter: &Painter, center: Pos2, size: f32, color: Color32) {
    let w = size;
    let h = size * 0.78;
    let l = center.x - w * 0.5;
    let t = center.y - h * 0.5;
    // Back tab
    let tab = Rect::from_min_size(Pos2::new(l, t), Vec2::new(w * 0.44, h * 0.28));
    painter.rect_filled(tab, 2.0, color);
    // Main folder body
    let body = Rect::from_min_size(Pos2::new(l, t + h * 0.18), Vec2::new(w, h * 0.82));
    painter.rect_filled(body, 2.5, color);
}
pub fn draw_star(painter: &Painter, center: Pos2, outer_r: f32, filled: bool, color: Color32) {
    let mut pts = Vec::with_capacity(10);
    let inner_r = outer_r * 0.44;
    for i in 0..10 {
        let angle = -std::f32::consts::FRAC_PI_2 + i as f32 * std::f32::consts::PI / 5.0;
        let r = if i % 2 == 0 { outer_r } else { inner_r };
        pts.push(Pos2::new(center.x + r * angle.cos(), center.y + r * angle.sin()));
    }
    if filled {
        painter.add(egui::Shape::convex_polygon(pts, color, Stroke::NONE));
    } else {
        painter.add(egui::Shape::closed_line(pts, Stroke::new(1.25, color)));
    }
}

pub fn draw_clock(painter: &Painter, center: Pos2, size: f32, color: Color32) {
    let r = size * 0.44;
    let stroke = Stroke::new(1.25, color);
    painter.circle_stroke(center, r, stroke);
    painter.line_segment([center, Pos2::new(center.x, center.y - r * 0.58)], stroke);
    painter.line_segment([center, Pos2::new(center.x + r * 0.45, center.y + r * 0.12)], stroke);
}
pub fn draw_search(painter: &Painter, center: Pos2, size: f32, color: Color32) {
    let r = size * 0.32;
    let c = Pos2::new(center.x - size * 0.08, center.y - size * 0.08);
    let stroke = Stroke::new(1.4, color);
    painter.circle_stroke(c, r, stroke);
    painter.line_segment(
        [
            Pos2::new(c.x + r * 0.72, c.y + r * 0.72),
            Pos2::new(center.x + size * 0.42, center.y + size * 0.42),
        ],
        stroke,
    );
}

pub fn draw_shield_check(painter: &Painter, center: Pos2, size: f32, color: Color32) {
    let s = size * 0.44;
    let pts = vec![
        Pos2::new(center.x, center.y - s * 1.1),
        Pos2::new(center.x + s * 0.9, center.y - s * 0.65),
        Pos2::new(center.x + s * 0.8, center.y + s * 0.32),
        Pos2::new(center.x, center.y + s * 1.1),
        Pos2::new(center.x - s * 0.8, center.y + s * 0.32),
        Pos2::new(center.x - s * 0.9, center.y - s * 0.65),
    ];
    let stroke = Stroke::new(1.3, color);
    painter.add(egui::Shape::closed_line(pts, stroke));
    painter.line_segment(
        [
            Pos2::new(center.x - s * 0.32, center.y),
            Pos2::new(center.x - s * 0.05, center.y + s * 0.28),
        ],
        stroke,
    );
    painter.line_segment(
        [
            Pos2::new(center.x - s * 0.05, center.y + s * 0.28),
            Pos2::new(center.x + s * 0.38, center.y - s * 0.25),
        ],
        stroke,
    );
}

pub fn draw_gear(painter: &Painter, center: Pos2, size: f32, color: Color32) {
    let outer_r = size * 0.44;
    let inner_r = size * 0.22;
    let stroke = Stroke::new(1.3, color);
    painter.circle_stroke(center, outer_r * 0.78, stroke);
    painter.circle_stroke(center, inner_r, stroke);
    for i in 0..8 {
        let a = i as f32 * std::f32::consts::FRAC_PI_4;
        painter.line_segment(
            [
                Pos2::new(center.x + outer_r * 0.72 * a.cos(), center.y + outer_r * 0.72 * a.sin()),
                Pos2::new(center.x + outer_r * 1.05 * a.cos(), center.y + outer_r * 1.05 * a.sin()),
            ],
            Stroke::new(1.8, color),
        );
    }
}

pub fn draw_sun(painter: &Painter, center: Pos2, size: f32, color: Color32) {
    let r = size * 0.24;
    let stroke = Stroke::new(1.3, color);
    painter.circle_stroke(center, r, stroke);
    for i in 0..8 {
        let a = i as f32 * std::f32::consts::FRAC_PI_4;
        painter.line_segment(
            [
                Pos2::new(center.x + (r + 2.2) * a.cos(), center.y + (r + 2.2) * a.sin()),
                Pos2::new(center.x + (r + 4.4) * a.cos(), center.y + (r + 4.4) * a.sin()),
            ],
            stroke,
        );
    }
}

pub fn draw_upload_tray(painter: &Painter, center: Pos2, size: f32, color: Color32) {
    let s = size * 0.42;
    let stroke = Stroke::new(1.6, color);
    // Arrow up
    painter.line_segment(
        [Pos2::new(center.x, center.y + s * 0.45), Pos2::new(center.x, center.y - s * 0.65)],
        stroke,
    );
    painter.line_segment(
        [
            Pos2::new(center.x - s * 0.42, center.y - s * 0.22),
            Pos2::new(center.x, center.y - s * 0.65),
        ],
        stroke,
    );
    painter.line_segment(
        [
            Pos2::new(center.x + s * 0.42, center.y - s * 0.22),
            Pos2::new(center.x, center.y - s * 0.65),
        ],
        stroke,
    );
    // Tray bottom
    let pts = vec![
        Pos2::new(center.x - s * 0.85, center.y + s * 0.25),
        Pos2::new(center.x - s * 0.85, center.y + s * 0.82),
        Pos2::new(center.x + s * 0.85, center.y + s * 0.82),
        Pos2::new(center.x + s * 0.85, center.y + s * 0.25),
    ];
    painter.add(egui::Shape::line(pts, stroke));
}

pub fn draw_grid_icon(painter: &Painter, center: Pos2, size: f32, color: Color32) {
    let sq = size * 0.34;
    let gap = size * 0.14;
    for dx in [-1.0f32, 1.0] {
        for dy in [-1.0f32, 1.0] {
            let c = Pos2::new(center.x + dx * (sq * 0.5 + gap * 0.5), center.y + dy * (sq * 0.5 + gap * 0.5));
            painter.rect_stroke(
                Rect::from_center_size(c, Vec2::splat(sq)),
                1.0,
                Stroke::new(1.2, color),
                egui::StrokeKind::Inside,
            );
        }
    }
}

pub fn draw_list_icon(painter: &Painter, center: Pos2, size: f32, color: Color32) {
    let w = size * 0.44;
    let stroke = Stroke::new(1.4, color);
    for dy in [-0.3f32, 0.0, 0.3] {
        let y = center.y + size * dy;
        painter.line_segment([Pos2::new(center.x - w, y), Pos2::new(center.x + w, y)], stroke);
    }
}

pub fn draw_refresh(painter: &Painter, center: Pos2, size: f32, color: Color32) {
    let r = size * 0.36;
    let stroke = Stroke::new(1.3, color);
    painter.circle_stroke(center, r, stroke);
    painter.circle_filled(Pos2::new(center.x + r * 0.72, center.y - r * 0.62), 1.8, color);
}

pub fn draw_info(painter: &Painter, center: Pos2, size: f32, color: Color32) {
    let r = size * 0.44;
    let stroke = Stroke::new(1.25, color);
    painter.circle_stroke(center, r, stroke);
    painter.circle_filled(Pos2::new(center.x, center.y - r * 0.42), 1.1, color);
    painter.line_segment(
        [Pos2::new(center.x, center.y - r * 0.05), Pos2::new(center.x, center.y + r * 0.48)],
        stroke,
    );
}

pub fn draw_dashed_rect(painter: &Painter, rect: Rect, color: Color32, dash: f32, gap: f32) {
    let stroke = Stroke::new(1.1, color);
    let draw_seg = |a: Pos2, b: Pos2| {
        let delta = b - a;
        let len = delta.length();
        if len <= 0.0 {
            return;
        }
        let dir = delta / len;
        let mut t = 0.0;
        while t < len {
            let end = (t + dash).min(len);
            painter.line_segment([a + dir * t, a + dir * end], stroke);
            t += dash + gap;
        }
    };
    draw_seg(rect.left_top(), rect.right_top());
    draw_seg(rect.right_top(), rect.right_bottom());
    draw_seg(rect.right_bottom(), rect.left_bottom());
    draw_seg(rect.left_bottom(), rect.left_top());
}
