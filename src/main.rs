use eframe::egui;

mod app;
mod config;
mod diagnostics;

fn main() -> eframe::Result<()> {
    diagnostics::begin();
    diagnostics::mark("framework_initialization");

    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title(config::APP_NAME)
            .with_inner_size([config::WINDOW_WIDTH, config::WINDOW_HEIGHT])
            .with_min_inner_size([900.0, 600.0])
            .with_icon(app_icon()),
        ..Default::default()
    };

    let result = eframe::run_native(
        config::APP_NAME,
        options,
        Box::new(|cc| Ok(Box::new(app::SaifCordApp::new(cc)))),
    );
    diagnostics::mark("application_exit");
    result
}

fn app_icon() -> egui::IconData {
    let size = 64;
    let mut rgba = Vec::with_capacity(size * size * 4);
    for y in 0..size {
        for x in 0..size {
            let dx = x as f32 - 32.0;
            let dy = y as f32 - 32.0;
            let inside = dx * dx + dy * dy < 29.0 * 29.0;
            let (r, g, b) = if inside { (82, 105, 245) } else { (15, 18, 27) };
            rgba.extend_from_slice(&[r, g, b, if inside { 255 } else { 0 }]);
        }
    }
    egui::IconData { rgba, width: size as u32, height: size as u32 }
}
