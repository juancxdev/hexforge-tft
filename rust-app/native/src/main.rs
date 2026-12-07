#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod assets;
mod builder;
mod data;
mod hex;
mod model;
mod overlay;
mod synergy;
mod theme;

use std::sync::{Arc, Mutex};

fn overlay_id() -> egui::ViewportId {
    egui::ViewportId::from_hash_of("hexforge-overlay")
}

fn overlay_viewport() -> egui::ViewportBuilder {
    egui::ViewportBuilder::default()
        .with_title("Hexforge Overlay")
        .with_inner_size([344.0, 300.0])
        .with_min_inner_size([320.0, 220.0])
        .with_decorations(false)
        .with_transparent(true)
        .with_always_on_top()
        .with_taskbar(false)
        .with_resizable(true)
        .with_position([48.0, 48.0])
}

struct Hexforge {
    shared: Arc<Mutex<app::Shared>>,
    overlay_was_open: bool,
}

impl Hexforge {
    fn new(cc: &eframe::CreationContext<'_>) -> Self {
        cc.egui_ctx.set_theme(egui::ThemePreference::Dark);
        cc.egui_ctx.all_styles_mut(|style| {
            style.visuals = egui::Visuals::dark();
            style.visuals.panel_fill = theme::BG;
            style.visuals.window_fill = theme::PANEL;
            style.visuals.extreme_bg_color = theme::BG_2;
            style.visuals.faint_bg_color = theme::PANEL_2;
            style.visuals.widgets.noninteractive.bg_stroke =
                egui::Stroke::new(1.0, theme::line(18));
            style.visuals.widgets.inactive.bg_stroke = egui::Stroke::new(1.0, theme::line(20));
            style.spacing.item_spacing = egui::vec2(6.0, 5.0);
            style.spacing.button_padding = egui::vec2(9.0, 4.0);
        });

        Self {
            shared: Arc::new(Mutex::new(app::Shared::new())),
            overlay_was_open: false,
        }
    }
}

impl eframe::App for Hexforge {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        {
            let mut shared = self.shared.lock().unwrap();
            builder::draw(&mut shared, ui);
        }

        let opened = self.shared.lock().unwrap().overlay_open;
        if opened {
            let shared = Arc::clone(&self.shared);
            ctx.show_viewport_deferred(overlay_id(), overlay_viewport(), move |ui, _class| {
                match shared.try_lock() {
                    Ok(mut state) => overlay::draw(ui, &mut state),
                    Err(_) => ui.ctx().request_repaint(),
                }
            });
        } else if self.overlay_was_open {
            ctx.send_viewport_cmd_to(overlay_id(), egui::ViewportCommand::Close);
        }
        self.overlay_was_open = opened;
    }

    fn clear_color(&self, _visuals: &egui::Visuals) -> [f32; 4] {
        // Transparent clear so the overlay viewport can be frameless with soft edges.
        // The main window paints every pixel with opaque panels.
        [0.0, 0.0, 0.0, 0.0]
    }

    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        if let Ok(shared) = self.shared.lock() {
            let _ = model::save(&shared.state);
        }
    }
}

fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("Hexforge · TFT Comp Studio")
            .with_inner_size([1280.0, 820.0])
            .with_min_inner_size([1180.0, 720.0])
            .with_maximized(true)
            .with_transparent(true),
        ..Default::default()
    };

    eframe::run_native(
        "Hexforge · TFT Comp Studio",
        options,
        Box::new(|cc| Ok(Box::new(Hexforge::new(cc)))),
    )
}
