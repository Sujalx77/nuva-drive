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
use eframe::egui::ViewportBuilder;

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: ViewportBuilder::default()
            .with_title("Nuva Drive")
            .with_inner_size([1320.0, 820.0])
            .with_min_inner_size([900.0, 580.0])
            .with_decorations(true), // Native OS frame with Minimize, Maximize & Close buttons
        ..Default::default()
    };

    eframe::run_native(
        "Nuva Drive",
        options,
        Box::new(|cc| Ok(Box::new(NuvaDriveApp::new(cc)))),
    )
}
