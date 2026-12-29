use egui::{Color32, Context, Pos2, Rect, Stroke, Vec2};

/// Pure Rust 60fps motion & premium micro-interaction primitives inspired by
/// React Bits (SpotlightCard, ShinyText, StarBorder, breathing dots) and
/// Appllama motion choreography. Zero external dependencies.

#[inline]
pub fn ease_out_cubic(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    1.0 - (1.0 - t).powi(3)
}

#[inline]
pub fn ease_out_expo(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    if t >= 1.0 {
        1.0
    } else {
        1.0 - 2.0f32.powf(-10.0 * t)
    }
}
/// Smoothly animates a boolean state between 0.0 and 1.0 using egui's built-in
/// animation cache.
#[inline]
pub fn smooth_hover(ctx: &Context, id: egui::Id, active: bool, duration_secs: f32) -> f32 {
    ctx.animate_bool_with_time(id, active, duration_secs)
}

/// Soft layered drop shadow that makes cards float above the canvas.
pub fn draw_soft_shadow(painter: &egui::Painter, rect: Rect, rounding: f32, strength: f32) {
    if strength <= 0.01 {
        return;
    }
    let layers = 5;
    for i in 0..layers {
        let e = i as f32 * 2.2;
        let a = ((1.0 - i as f32 / layers as f32) * 22.0 * strength).clamp(0.0, 48.0) as u8;
        if a == 0 {
            continue;
        }
        painter.rect_filled(
            rect.translate(Vec2::new(0.0, 2.0 + i as f32 * 1.5)).expand(e),
            rounding + e * 0.7,
            Color32::from_black_alpha(a),
        );
    }
}
/// Expanding ring used for drag-and-drop "live" feedback.
pub fn draw_ring_pulse(
    painter: &egui::Painter,
    rect: Rect,
    rounding: f32,
    t: f32,
    color: Color32,
    max_alpha: u8,
) {
    let t = t.clamp(0.0, 1.0);
    let alpha = ((1.0 - t) * max_alpha as f32) as u8;
    if alpha == 0 {
        return;
    }
    let expand = t * 10.0;
    painter.rect_stroke(
        rect.expand(expand),
        rounding + expand,
        Stroke::new(
            1.4,
            Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), alpha),
        ),
        egui::StrokeKind::Middle,
    );
}

/// Slow diagonal sheen shown only while a card is hovered.
pub fn draw_hover_sheen(painter: &egui::Painter, rect: Rect, time_secs: f64, strength: f32) {
    if strength <= 0.01 {
        return;
    }
    let period = 2.4;
    let phase = ((time_secs % period) / period) as f32;
    if phase > 0.55 {
        return;
    }
    let p = ease_out_cubic(phase / 0.55);
    let band_w = (rect.width() * 0.30).max(26.0);
    let cx = rect.left() - band_w + (rect.width() + band_w * 2.0) * p;
    let clipped = painter.with_clip_rect(rect);
    let slices = 4;
    for i in 0..slices {
        let t = i as f32 / (slices - 1) as f32;
        let dist = (t - 0.5).abs() * 2.0;
        let a = ((1.0 - dist) * 16.0 * strength).clamp(0.0, 20.0) as u8;
        if a == 0 {
            continue;
        }
        let x0 = cx + (t - 0.5) * band_w;
        let pts = vec![
            Pos2::new(x0 + 8.0, rect.top()),
            Pos2::new(x0 + band_w / slices as f32 + 8.0, rect.top()),
            Pos2::new(x0 + band_w / slices as f32 - 8.0, rect.bottom()),
            Pos2::new(x0 - 8.0, rect.bottom()),
        ];
        clipped.add(egui::Shape::convex_polygon(
            pts,
            Color32::from_rgba_unmultiplied(255, 255, 255, a),
            Stroke::NONE,
        ));
    }
}