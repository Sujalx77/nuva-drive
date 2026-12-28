use egui::{Color32, Context, Pos2, Rect, Stroke};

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

/// React Bits `SpotlightCard` effect: draws a soft cursor-tracking radial glow
/// clipped cleanly to `rect`.
pub fn draw_spotlight_glow(
    painter: &egui::Painter,
    rect: Rect,
    pointer_pos: Option<Pos2>,
    color: Color32,
    intensity: f32,
) {
    if intensity <= 0.01 {
        return;
    }
    let Some(pos) = pointer_pos else {
        return;
    };
    if !rect.expand(40.0).contains(pos) {
        return;
    }
    let clipped = painter.with_clip_rect(rect);
    let rings = 6;
    let max_r = (rect.width().max(rect.height())) * 0.62;
    for i in (0..rings).rev() {
        let t = (i + 1) as f32 / rings as f32;
        let r = max_r * t;
        let alpha = ((1.0 - t) * (1.0 - t) * 46.0 * intensity).clamp(0.0, 64.0) as u8;
        if alpha > 0 {
            clipped.circle_filled(pos, r, Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), alpha));
        }
    }
}

/// React Bits `ShinyText` / shimmer sweep: draws a crisp diagonal light sheen
/// gliding across a button or progress bar at steady intervals.
pub fn draw_shimmer_sweep(
    painter: &egui::Painter,
    rect: Rect,
    time_secs: f64,
    period_secs: f64,
    alpha_max: u8,
) {
    let phase = ((time_secs % period_secs) / period_secs) as f32;
    // Active sweep occupies the first 45% of each cycle; rests cleanly for the rest
    if phase > 0.45 {
        return;
    }
    let p = ease_out_cubic(phase / 0.45);
    let band_w = (rect.width() * 0.32).max(28.0);
    let cx = rect.left() - band_w + (rect.width() + band_w * 2.0) * p;
    let clipped = painter.with_clip_rect(rect);
    let slices = 5;
    for i in 0..slices {
        let t = i as f32 / (slices - 1) as f32;
        let dist = (t - 0.5).abs() * 2.0; // 0 at center, 1 at edge
        let a = ((1.0 - dist) * alpha_max as f32) as u8;
        let x0 = cx + (t - 0.5) * band_w;
        let pts = vec![
            Pos2::new(x0 + 6.0, rect.top()),
            Pos2::new(x0 + band_w / slices as f32 + 6.0, rect.top()),
            Pos2::new(x0 + band_w / slices as f32 - 6.0, rect.bottom()),
            Pos2::new(x0 - 6.0, rect.bottom()),
        ];
        clipped.add(egui::Shape::convex_polygon(
            pts,
            Color32::from_rgba_unmultiplied(255, 255, 255, a),
            Stroke::NONE,
        ));
    }
}

/// Subtle breathing status dot (Telegram Connected indicator).
pub fn draw_breathing_dot(
    painter: &egui::Painter,
    center: Pos2,
    base_radius: f32,
    color: Color32,
    time_secs: f64,
) {
    let wave = ((time_secs * 2.4).sin() * 0.5 + 0.5) as f32;
    let halo_r = base_radius + 1.8 + wave * 4.2;
    let halo_alpha = ((1.0 - wave) * 90.0).clamp(12.0, 95.0) as u8;
    painter.circle_filled(
        center,
        halo_r,
        Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), halo_alpha),
    );
    painter.circle_filled(center, base_radius, color);
}

/// Subtle animated aurora/glow accent along the top edge of the active dropzone.
pub fn draw_aurora_line(painter: &egui::Painter, rect: Rect, time_secs: f64, color: Color32) {
    let wave = ((time_secs * 1.4).sin() * 0.5 + 0.5) as f32;
    let w = rect.width() * (0.28 + wave * 0.14);
    let x = rect.left() + (rect.width() - w) * (((time_secs * 0.25).sin() * 0.5 + 0.5) as f32);
    let clipped = painter.with_clip_rect(rect);
    let layers = 4;
    for i in 0..layers {
        let expand = i as f32 * 2.5;
        let a = (50 - i * 11).max(6) as u8;
        clipped.rect_filled(
            Rect::from_min_max(
                Pos2::new(x - expand * 4.0, rect.top()),
                Pos2::new(x + w + expand * 4.0, rect.top() + 2.5 + expand),
            ),
            4.0,
            Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), a),
        );
    }
}
