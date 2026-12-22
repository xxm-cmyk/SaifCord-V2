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
    let image = image::load_from_memory(include_bytes!("../assets/saifcord.png"))
        .expect("SaifCord application logo must be a valid PNG")
        .into_rgba8();
    let (width, height) = image.dimensions();

    egui::IconData {
        rgba: image.into_raw(),
        width,
        height,
    }
}
