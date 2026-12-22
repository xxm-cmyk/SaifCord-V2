//! Small, compile-time application configuration.
//!
//! Keep startup configuration dependency-free. Runtime preferences will be
//! introduced later, once the settings model exists.

pub const APP_NAME: &str = "SaifCord V2";
pub const APP_VERSION: &str = env!("CARGO_PKG_VERSION");

pub const WINDOW_WIDTH: f32 = 960.0;
pub const WINDOW_HEIGHT: f32 = 640.0;

pub const COLOR_BACKGROUND: u32 = 0x0b1020;
pub const COLOR_FOREGROUND: u32 = 0xf8fafc;
pub const COLOR_MUTED: u32 = 0x94a3b8;
