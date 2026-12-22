use eframe::egui;

pub const APP_NAME: &str = "SaifCord";
pub const APP_VERSION: &str = env!("CARGO_PKG_VERSION");

pub const WINDOW_WIDTH: f32 = 1180.0;
pub const WINDOW_HEIGHT: f32 = 760.0;

pub const BACKGROUND: egui::Color32 = egui::Color32::from_rgb(15, 17, 24);
pub const SIDEBAR: egui::Color32 = egui::Color32::from_rgb(19, 22, 31);
pub const PANEL: egui::Color32 = egui::Color32::from_rgb(25, 29, 40);
pub const PANEL_HOVER: egui::Color32 = egui::Color32::from_rgb(36, 42, 57);
pub const ACCENT: egui::Color32 = egui::Color32::from_rgb(91, 111, 245);
pub const TEXT: egui::Color32 = egui::Color32::from_rgb(238, 241, 250);
pub const MUTED: egui::Color32 = egui::Color32::from_rgb(145, 153, 173);
pub const GREEN: egui::Color32 = egui::Color32::from_rgb(72, 196, 139);
