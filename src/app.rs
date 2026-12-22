use eframe::egui::{self, Align, Color32, FontId, Layout, RichText, ScrollArea, Stroke, TextEdit};
use crate::{config, diagnostics};

#[derive(Clone, Copy, PartialEq, Eq)]
enum Page { Chat, Friends, Settings }

struct Message {
    author: String,
    body: String,
    time: String,
    mine: bool,
}

pub struct SaifCordApp {
    page: Page,
    selected_server: usize,
    selected_channel: String,
    draft: String,
    messages: Vec<Message>,
    font_size: f32,
    compact_messages: bool,
    show_timestamps: bool,
    show_demo_notice: bool,
}

impl SaifCordApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let mut style = (*cc.egui_ctx.style()).clone();
        style.visuals = egui::Visuals::dark();
        style.visuals.panel_fill = config::BACKGROUND;
        style.visuals.window_fill = config::PANEL;
        style.visuals.widgets.noninteractive.bg_fill = config::SIDEBAR;
        style.visuals.widgets.inactive.bg_fill = config::PANEL;
        style.visuals.widgets.hovered.bg_fill = config::PANEL_HOVER;
        style.visuals.widgets.active.bg_fill = config::ACCENT;
        style.visuals.selection.bg_fill = config::ACCENT;
        style.visuals.override_text_color = Some(config::TEXT);
        style.spacing.item_spacing = egui::vec2(8.0, 8.0);
        cc.egui_ctx.set_style(style);

        Self {
            page: Page::Chat,
            selected_server: 0,
            selected_channel: "general".into(),
            draft: String::new(),
            messages: vec![
                Message { author: "SaifCord".into(), body: "Welcome to SaifCord. A fresh space for your conversations.".into(), time: "09:41".into(), mine: false },
                Message { author: "Nova".into(), body: "The native desktop experience is taking shape.".into(), time: "09:42".into(), mine: false },
                Message { author: "SaifCord".into(), body: "This preview keeps messages locally. Live sign-in and network messaging are not connected yet.".into(), time: "09:42".into(), mine: false },
            ],
            font_size: 15.0,
            compact_messages: false,
            show_timestamps: true,
            show_demo_notice: true,
        }
    }

    fn send_message(&mut self) {
        let body = self.draft.trim();
        if !body.is_empty() {
            self.messages.push(Message { author: "You".into(), body: body.into(), time: "now".into(), mine: true });
            self.draft.clear();
        }
    }

    fn nav_button(ui: &mut egui::Ui, label: &str, selected: bool) -> bool {
        let fill = if selected { config::ACCENT } else { config::PANEL };
        ui.add_sized([ui.available_width(), 38.0],
            egui::Button::new(RichText::new(label).color(config::TEXT).strong())
                .fill(fill).stroke(Stroke::NONE).corner_radius(9.0)
        ).clicked()
    }

    fn server_rail(&mut self, ctx: &egui::Context) {
        egui::SidePanel::left("server_rail").exact_width(72.0).resizable(false)
            .frame(egui::Frame::new().fill(Color32::from_rgb(12, 14, 20)).inner_margin(10.0))
            .show(ctx, |ui| {
                ui.vertical_centered(|ui| {
                    ui.add_space(3.0);
                    ui.add_sized([48.0, 48.0], egui::Button::new(
                        RichText::new("S").font(FontId::proportional(27.0)).strong().color(Color32::WHITE)
                    ).fill(config::ACCENT).corner_radius(16.0));
                    ui.add_space(15.0);
                    ui.separator();
                    ui.add_space(12.0);
                    for (index, mark) in ["H", "G", "D"].iter().enumerate() {
                        let fill = if self.selected_server == index { config::ACCENT } else { config::PANEL };
                        if ui.add_sized([46.0, 46.0], egui::Button::new(
                            RichText::new(*mark).font(FontId::proportional(18.0)).strong().color(config::TEXT)
                        ).fill(fill).stroke(Stroke::NONE).corner_radius(15.0)).clicked() {
                            self.selected_server = index;
                            self.page = Page::Chat;
                        }
                        ui.add_space(9.0);
                    }
                    let _ = ui.add_sized([46.0, 46.0], egui::Button::new(
                        RichText::new("+").size(25.0).color(config::GREEN)
                    ).fill(config::PANEL).stroke(Stroke::NONE).corner_radius(15.0));
                    ui.with_layout(Layout::bottom_up(Align::Center), |ui| {
                        let _ = ui.add_sized([42.0, 42.0], egui::Button::new(
                            RichText::new("⚙").size(19.0).color(config::MUTED)
                        ).fill(config::PANEL).corner_radius(14.0));
                    });
                });
            });
    }

    fn navigation_panel(&mut self, ctx: &egui::Context) {
        egui::SidePanel::left("navigation").exact_width(224.0).resizable(false)
            .frame(egui::Frame::new().fill(config::SIDEBAR).inner_margin(14.0))
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.label(RichText::new("SaifCord").size(20.0).strong());
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| { ui.label(RichText::new("⌄").color(config::MUTED)); });
                });
                ui.label(RichText::new("YOUR SPACE").size(10.0).strong().color(config::MUTED));
                ui.add_space(18.0);
                if Self::nav_button(ui, "⌂   Messages", self.page == Page::Chat) { self.page = Page::Chat; }
                if Self::nav_button(ui, "♙   Friends", self.page == Page::Friends) { self.page = Page::Friends; }
                if Self::nav_button(ui, "⚙   Settings", self.page == Page::Settings) { self.page = Page::Settings; }

                if self.page == Page::Chat {
                    ui.add_space(24.0);
                    ui.label(RichText::new("TEXT CHANNELS").size(10.0).strong().color(config::MUTED));
                    for channel in ["general", "announcements", "off-topic"] {
                        if Self::nav_button(ui, &format!("#  {channel}"), self.selected_channel == channel) {
                            self.selected_channel = channel.into();
                        }
                    }
                    ui.add_space(18.0);
                    ui.label(RichText::new("VOICE CHANNELS").size(10.0).strong().color(config::MUTED));
                    ui.label(RichText::new("◖  Lounge").color(config::MUTED));
                }

                ui.with_layout(Layout::bottom_up(Align::Min), |ui| {
                    ui.horizontal(|ui| {
                        ui.add_sized([34.0, 34.0], egui::Button::new(RichText::new("S").strong().color(Color32::WHITE)).fill(config::ACCENT).corner_radius(12.0));
                        ui.vertical(|ui| {
                            ui.label(RichText::new("Saif").strong());
                            ui.label(RichText::new("Local preview").size(10.0).color(config::MUTED));
                        });
                    });
                });
            });
    }

    fn member_panel(&mut self, ctx: &egui::Context) {
        if self.page != Page::Chat { return; }
        egui::SidePanel::right("member_list")
            .exact_width(190.0)
            .resizable(false)
            .frame(egui::Frame::new().fill(config::SIDEBAR).inner_margin(egui::Margin::same(14)))
            .show(ctx, |ui| {
                ui.label(RichText::new("ONLINE — 3").size(10.0).strong().color(config::MUTED));
                ui.add_space(10.0);
                for (name, status, mark) in [("Saif", "Playing locally", "S"), ("Nova", "Online", "N"), ("Pixel", "Building SaifCord", "P")] {
                    ui.horizontal(|ui| {
                        ui.add_sized([30.0, 30.0], egui::Button::new(RichText::new(mark).strong())
                            .fill(config::PANEL).stroke(Stroke::NONE).corner_radius(10.0));
                        ui.vertical(|ui| {
                            ui.label(RichText::new(name).strong().size(12.0));
                            ui.label(RichText::new(status).size(10.0).color(config::MUTED));
                        });
                    });
                    ui.add_space(9.0);
                }
                ui.add_space(14.0);
                ui.label(RichText::new("OFFLINE — 2").size(10.0).strong().color(config::MUTED));
                ui.add_space(10.0);
                for (name, mark) in [("Luma", "L"), ("Echo", "E")] {
                    ui.horizontal(|ui| {
                        ui.add_sized([30.0, 30.0], egui::Button::new(RichText::new(mark).strong())
                            .fill(config::PANEL).stroke(Stroke::NONE).corner_radius(10.0));
                        ui.label(RichText::new(name).color(config::MUTED).size(12.0));
                    });
                    ui.add_space(9.0);
                }
            });
    }

    fn chat_page(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            ui.label(RichText::new("#").size(22.0).color(config::MUTED));
            ui.heading(&self.selected_channel);
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.label(RichText::new("ⓘ").size(18.0).color(config::MUTED));
                ui.label(RichText::new("⌕").size(21.0).color(config::MUTED));
            });
        });
        ui.separator();

        if self.show_demo_notice {
            egui::Frame::new().fill(Color32::from_rgb(35, 40, 62)).corner_radius(8.0).inner_margin(10.0).show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label(RichText::new("Preview mode").strong());
                    ui.label(RichText::new("Messages are local only. Network connection is not available yet.").color(config::MUTED));
                    if ui.small_button("×").clicked() { self.show_demo_notice = false; }
                });
            });
            ui.add_space(8.0);
        }

        ScrollArea::vertical().auto_shrink([false, false]).stick_to_bottom(true).show(ui, |ui| {
            for message in &self.messages {
                ui.horizontal_top(|ui| {
                    let avatar = if message.mine { "S" } else { message.author.get(0..1).unwrap_or("?") };
                    ui.add_sized([36.0, 36.0], egui::Button::new(RichText::new(avatar).strong())
                        .fill(config::PANEL).stroke(Stroke::NONE).corner_radius(12.0));
                    ui.vertical(|ui| {
                        ui.horizontal(|ui| {
                            ui.label(RichText::new(&message.author).strong().color(if message.mine { config::GREEN } else { config::TEXT }));
                            if self.show_timestamps { ui.label(RichText::new(&message.time).size(10.0).color(config::MUTED)); }
                        });
                        ui.label(RichText::new(&message.body).size(self.font_size).color(config::TEXT));
                    });
                });
                ui.add_space(if self.compact_messages { 4.0 } else { 12.0 });
            }
        });

        ui.add_space(8.0);
        ui.horizontal(|ui| {
            ui.add_sized([34.0, 38.0], egui::Button::new(RichText::new("+").size(22.0).color(config::MUTED))
                .fill(config::PANEL).stroke(Stroke::NONE).corner_radius(10.0));
            let width = (ui.available_width() - 88.0).max(120.0);
            let response = ui.add_sized([width, 38.0], TextEdit::singleline(&mut self.draft)
                .hint_text(format!("Message #{}", self.selected_channel))
                .font(FontId::proportional(self.font_size)));
            let enter = response.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
            if ui.add_sized([76.0, 38.0], egui::Button::new("Send").fill(config::ACCENT).corner_radius(9.0)).clicked() || enter {
                self.send_message();
            }
        });
    }

    fn settings_page(&mut self, ui: &mut egui::Ui) {
        ui.heading("Settings");
        ui.label(RichText::new("Personalize your SaifCord experience.").color(config::MUTED));
        ui.add_space(18.0);
        egui::Frame::new().fill(config::SIDEBAR).corner_radius(12.0).inner_margin(16.0).show(ui, |ui| {
            ui.heading("Appearance");
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                ui.label("Message font size");
                ui.add(egui::Slider::new(&mut self.font_size, 12.0..=22.0).suffix(" px"));
            });
            ui.checkbox(&mut self.compact_messages, "Compact message spacing");
            ui.checkbox(&mut self.show_timestamps, "Show message timestamps");
        });
        ui.add_space(12.0);
        egui::Frame::new().fill(config::SIDEBAR).corner_radius(12.0).inner_margin(16.0).show(ui, |ui| {
            ui.heading("Application");
            ui.label(format!("Version {}", config::APP_VERSION));
            ui.label(RichText::new("Native desktop preview • Rust + egui").color(config::MUTED));
            ui.label(RichText::new("Network services are not connected in this build.").color(config::MUTED));
        });
    }

    fn friends_page(&mut self, ui: &mut egui::Ui) {
        ui.heading("Friends");
        ui.label(RichText::new("Your people, all in one place.").color(config::MUTED));
        ui.add_space(18.0);
        egui::Frame::new().fill(config::SIDEBAR).corner_radius(12.0).inner_margin(16.0).show(ui, |ui| {
            ui.label(RichText::new("No friends to show in preview mode.").color(config::MUTED));
        });
    }
}

impl eframe::App for SaifCordApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        diagnostics::mark_first_render();
        self.server_rail(ctx);
        self.navigation_panel(ctx);
        self.member_panel(ctx);
        egui::CentralPanel::default()
            .frame(egui::Frame::new().fill(config::BACKGROUND).inner_margin(egui::Margin::same(18)))
            .show(ctx, |ui| match self.page {
                Page::Chat => self.chat_page(ui),
                Page::Friends => self.friends_page(ui),
                Page::Settings => self.settings_page(ui),
            });
    }
}
