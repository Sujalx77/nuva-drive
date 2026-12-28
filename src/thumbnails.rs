use egui::{Color32, ColorImage, Context, TextureHandle, TextureOptions};

/// Generates vivid procedural thumbnails matching the 5 reference cards.
pub enum SampleArt {
    NightStreet,
    FoggyVideo,
    AbstractGlass,
    SunsetCity,
    MountainLake,
}

pub fn make_sample_texture(ctx: &Context, key: &str, kind: SampleArt) -> TextureHandle {
    let img = match kind {
        SampleArt::NightStreet => night_street(),
        SampleArt::FoggyVideo => foggy_video(),
        SampleArt::AbstractGlass => abstract_glass(),
        SampleArt::SunsetCity => sunset_city(),
        SampleArt::MountainLake => mountain_lake(),
    };
    ctx.load_texture(key, img, TextureOptions::LINEAR)
}

fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t.clamp(0.0, 1.0)
}

fn rgb(r: f32, g: f32, b: f32) -> Color32 {
    Color32::from_rgb(
        r.clamp(0.0, 255.0) as u8,
        g.clamp(0.0, 255.0) as u8,
        b.clamp(0.0, 255.0) as u8,
    )
}

fn night_street() -> ColorImage {
    let (w, h) = (480, 280);
    let mut img = ColorImage::new([w, h], Color32::BLACK);
    for y in 0..h {
        let ny = y as f32 / h as f32;
        for x in 0..w {
            let nx = x as f32 / w as f32;
            let center_dist = (nx - 0.56).abs();
            // Warm street glow down center corridor
            let glow = (1.0 - center_dist * 2.5).max(0.0).powf(1.6) * (0.4 + ny * 0.8);
            // Vertical building striations
            let building = ((nx * 36.0).sin().abs() * 0.25 + (nx * 14.0).cos() * 0.15) * (1.0 - glow * 0.5);
            let windows = if ((x / 10 + y / 14) % 5 == 0) && center_dist > 0.16 && ny < 0.72 {
                26.0
            } else {
                0.0
            };
            let car_light = if ny > 0.45 && ny < 0.88 && center_dist < 0.14 {
                ((ny * 28.0 + nx * 12.0).sin().max(0.0)).powf(3.0) * 140.0
            } else {
                0.0
            };
            let r = 24.0 + glow * 210.0 + windows * 1.4 + car_light + building * 30.0;
            let g = 18.0 + glow * 135.0 + windows * 0.9 + car_light * 0.85 + building * 20.0;
            let b = 28.0 + glow * 105.0 + windows * 0.5 + car_light * 0.5 + building * 42.0;
            img.pixels[y * w + x] = rgb(r, g, b);
        }
    }
    img
}

fn foggy_video() -> ColorImage {
    let (w, h) = (480, 280);
    let mut img = ColorImage::new([w, h], Color32::BLACK);
    for y in 0..h {
        let ny = y as f32 / h as f32;
        for x in 0..w {
            let nx = x as f32 / w as f32;
            let wave = (nx * 9.0 + (ny * 4.0).sin()).sin() * 14.0;
            let mist = (1.0 - (ny - 0.35).abs() * 1.8).max(0.0) * 110.0;
            let stripe = ((nx * 42.0).sin().abs()) * 14.0 * ny;
            let r = lerp(95.0, 28.0, ny) + mist * 0.85 + wave * 0.4;
            let g = lerp(128.0, 56.0, ny) + mist * 0.95 + stripe * 0.5;
            let b = lerp(132.0, 62.0, ny) + mist * 0.92 + wave * 0.3;
            img.pixels[y * w + x] = rgb(r, g, b);
        }
    }
    img
}

fn abstract_glass() -> ColorImage {
    let (w, h) = (480, 280);
    let mut img = ColorImage::new([w, h], Color32::BLACK);
    for y in 0..h {
        let ny = y as f32 / h as f32;
        for x in 0..w {
            let nx = x as f32 / w as f32;
            let rib = ((nx * 30.0 + (ny * 6.0).sin() * 2.2).sin() * 0.5 + 0.5).powf(2.2);
            let swirl = ((nx * 7.0 - ny * 5.0).cos() * 0.5 + 0.5).powf(1.8);
            let base = rib * swirl;
            let r = 14.0 + base * 185.0;
            let g = 16.0 + base * 188.0;
            let b = 26.0 + base * 225.0;
            img.pixels[y * w + x] = rgb(r, g, b);
        }
    }
    img
}

fn sunset_city() -> ColorImage {
    let (w, h) = (480, 280);
    let mut img = ColorImage::new([w, h], Color32::BLACK);
    for y in 0..h {
        let ny = y as f32 / h as f32;
        for x in 0..w {
            let nx = x as f32 / w as f32;
            let sky_r = lerp(42.0, 204.0, (ny * 1.45).min(1.0)) + (nx - 0.3).max(0.0) * 40.0;
            let sky_g = lerp(48.0, 148.0, (ny * 1.45).min(1.0));
            let sky_b = lerp(92.0, 118.0, (ny * 1.45).min(1.0));
            // Horizon silhouette
            let hline = 0.68 + (nx * 19.0).sin().abs() * 0.06;
            let is_building = ny > hline || (nx > 0.72 && nx < 0.74 && ny > 0.25);
            let (r, g, b) = if is_building {
                (16.0, 18.0, 26.0)
            } else {
                (sky_r, sky_g, sky_b)
            };
            img.pixels[y * w + x] = rgb(r, g, b);
        }
    }
    img
}

fn mountain_lake() -> ColorImage {
    let (w, h) = (480, 280);
    let mut img = ColorImage::new([w, h], Color32::BLACK);
    for y in 0..h {
        let ny = y as f32 / h as f32;
        for x in 0..w {
            let nx = x as f32 / w as f32;
            let hill = 0.30 + (nx * 4.5).sin() * 0.07 + (nx * 11.0).cos() * 0.025;
            let lake_line = 0.56;
            let (r, g, b) = if ny < hill {
                // Bright clear summer sky
                (lerp(135.0, 198.0, ny * 2.4), lerp(180.0, 224.0, ny * 2.4), lerp(235.0, 248.0, ny * 2.4))
            } else if ny < lake_line {
                // Forested green hillside
                let tree = ((nx * 60.0).sin() * (ny * 45.0).cos()).abs() * 28.0;
                (44.0 + tree * 0.7, 86.0 + tree * 1.2, 52.0 + tree * 0.4)
            } else {
                // Reflective blue mountain lake
                let ripple = ((ny * 95.0).sin() * 10.0) * (ny - lake_line) * 2.5;
                (lerp(72.0, 40.0, ny) + ripple, lerp(118.0, 74.0, ny) + ripple, lerp(158.0, 118.0, ny) + ripple)
            };
            img.pixels[y * w + x] = rgb(r, g, b);
        }
    }
    img
}
