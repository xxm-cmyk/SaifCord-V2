use gpui::{
    App, AppContext, Bounds, Context, IntoElement, ParentElement, QuitMode, Render, Styled,
    TaskExt, Window, WindowBounds, WindowOptions, div, px, rgb, size,
};
use gpui_platform::application;

struct SaifCordApp;

impl Render for SaifCordApp {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .size_full()
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .gap_2()
            .bg(rgb(0x0b1020))
            .text_color(rgb(0xf8fafc))
            .child(div().text_2xl().child("SaifCord V2"))
            .child(
                div()
                    .text_sm()
                    .text_color(rgb(0x94a3b8))
                    .child("Native foundation • Rust + GPUI"),
            )
    }
}

fn main() {
    application()
        .with_quit_mode(QuitMode::LastWindowClosed)
        .run(|cx: &mut App| {
            let bounds = Bounds::centered(None, size(px(960.0), px(640.0)), cx);

            cx.open_window(
                WindowOptions {
                    window_bounds: Some(WindowBounds::Windowed(bounds)),
                    ..Default::default()
                },
                |_, cx| cx.new(|_| SaifCordApp),
            )
            .detach_and_log_err(cx);

            cx.activate(true);
        });
}
