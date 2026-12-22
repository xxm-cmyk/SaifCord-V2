use gpui::{Context, IntoElement, ParentElement, Render, Styled, Window, div, rgb};

use crate::{config, diagnostics};

pub struct SaifCordApp;

impl Render for SaifCordApp {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        diagnostics::mark_first_render();

        div()
            .size_full()
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .gap_2()
            .bg(rgb(config::COLOR_BACKGROUND))
            .text_color(rgb(config::COLOR_FOREGROUND))
            .child(
                div()
                    .text_2xl()
                    .child(config::APP_NAME),
            )
            .child(
                div()
                    .text_sm()
                    .text_color(rgb(config::COLOR_MUTED))
                    .child("Native desktop foundation • Rust + GPUI"),
            )
            .child(
                div()
                    .text_sm()
                    .text_color(rgb(config::COLOR_MUTED))
                    .child(format!("Version {}", config::APP_VERSION)),
            )
            .child(
                div()
                    .text_sm()
                    .text_color(rgb(config::COLOR_MUTED))
                    .child("Arabic-first interface is planned for the next development phase."),
            )
    }
}
