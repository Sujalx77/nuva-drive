#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod icons;
mod model;
mod motion;
mod persistence;
mod providers;
mod stream_server;
mod telegram_worker;
mod theme;
#[allow(dead_code)]
mod thumbnails;

use app::NuvaDriveApp;
use eframe::egui::{IconData, ViewportBuilder};

fn load_window_icon() -> Option<IconData> {
    let bytes = include_bytes!("../assets/nuva_icon_64.png");
    let img = image::load_from_memory(bytes).ok()?.to_rgba8();
    let (width, height) = img.dimensions();
    Some(IconData {
        rgba: img.into_raw(),
        width,
        height,
    })
}

fn main() -> eframe::Result<()> {
    let mut viewport = ViewportBuilder::default()
        .with_title("Nuva Drive")
        .with_inner_size([1320.0, 820.0])
        .with_min_inner_size([900.0, 580.0])
        .with_decorations(true);

    if let Some(icon) = load_window_icon() {
        viewport = viewport.with_icon(icon);
    }

    let options = eframe::NativeOptions {
        viewport,
        ..Default::default()
    };

    eframe::run_native(
        "Nuva Drive",
        options,
        Box::new(|cc| Ok(Box::new(NuvaDriveApp::new(cc)))),
    )
}
