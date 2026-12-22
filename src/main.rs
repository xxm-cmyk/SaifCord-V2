mod app;
mod config;
mod diagnostics;

use gpui::{
    App, AppContext, Bounds, QuitMode, TaskExt, WindowBounds, WindowOptions, px, size,
};
use gpui_platform::application;

use app::SaifCordApp;

fn main() {
    diagnostics::begin();
    diagnostics::mark("gpui_initialization");

    application()
        .with_quit_mode(QuitMode::LastWindowClosed)
        .run(|cx: &mut App| {
            diagnostics::mark("application_ready");

            let bounds = Bounds::centered(
                None,
                size(px(config::WINDOW_WIDTH), px(config::WINDOW_HEIGHT)),
                cx,
            );

            cx.open_window(
                WindowOptions {
                    window_bounds: Some(WindowBounds::Windowed(bounds)),
                    ..Default::default()
                },
                |_, cx| cx.new(|_| SaifCordApp),
            )
            .detach_and_log_err(cx);

            diagnostics::mark("window_open_requested");
            cx.activate(true);
        });
}
