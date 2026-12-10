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

#[cfg(windows)]
mod win {
    #[link(name = "user32")]
    extern "system" {
        fn GetKeyboardState(buffer: *mut u8) -> i32;
        fn SetKeyboardState(buffer: *const u8) -> i32;
        fn GetKeyState(vk: i32) -> i16;
        fn GetAsyncKeyState(vk: i32) -> i16;
    }

    /// After alt-tabbing back, the window queue can keep Alt marked as held
    /// down even when the key is physically released. Windows then delivers
    /// every typed character as a system key (`WM_SYSCHAR`) and the default
    /// window procedure answers with the menu "ding" on each key press.
    pub fn clear_ghost_alt() {
        unsafe {
            let mut state = [0u8; 256];
            if GetKeyboardState(state.as_mut_ptr()) == 0 {
                return;
            }
            let queued_alt = GetKeyState(0x12) as u16 & 0x8000 != 0;
            let physical_alt = GetAsyncKeyState(0x12) as u16 & 0x8000 != 0;
            if queued_alt && !physical_alt {
                state[0x12] = 0;
                state[0xA4] = 0;
                state[0xA5] = 0;
                SetKeyboardState(state.as_ptr());
            }
        }
    }
}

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
    was_focused: bool,
}

impl Hexforge {
    fn new(cc: &eframe::CreationContext<'_>) -> Self {
        install_fonts(&cc.egui_ctx);
        cc.egui_ctx.set_theme(egui::ThemePreference::Dark);
        cc.egui_ctx.all_styles_mut(|style| {
            style.visuals = egui::Visuals::dark();
            style.visuals.panel_fill = theme::BG;
            style.visuals.window_fill = theme::BG_2;
            style.visuals.extreme_bg_color = theme::INPUT;
            style.visuals.faint_bg_color = theme::PANEL_2;
            style.visuals.override_text_color = Some(theme::TEXT_SOFT);
            style.visuals.selection.bg_fill = theme::alpha(theme::GOLD, 54);
            style.visuals.selection.stroke = egui::Stroke::new(1.0, theme::GOLD);

            style.visuals.widgets.noninteractive.bg_fill = theme::PANEL_2;
            style.visuals.widgets.noninteractive.bg_stroke =
                egui::Stroke::new(1.0, theme::BORDER_SOFT);
            style.visuals.widgets.noninteractive.fg_stroke =
                egui::Stroke::new(1.0, theme::TEXT_SOFT);

            style.visuals.widgets.inactive.bg_fill = theme::INPUT;
            style.visuals.widgets.inactive.weak_bg_fill = theme::INPUT;
            style.visuals.widgets.inactive.bg_stroke = egui::Stroke::new(1.0, theme::BORDER);
            style.visuals.widgets.inactive.fg_stroke = egui::Stroke::new(1.0, theme::TEXT_SOFT);

            style.visuals.widgets.hovered.bg_fill = theme::PANEL_3;
            style.visuals.widgets.hovered.weak_bg_fill = theme::PANEL_3;
            style.visuals.widgets.hovered.bg_stroke =
                egui::Stroke::new(1.0, theme::alpha(theme::GOLD, 120));
            style.visuals.widgets.hovered.fg_stroke = egui::Stroke::new(1.0, theme::TEXT);

            style.visuals.widgets.active.bg_fill = theme::GOLD;
            style.visuals.widgets.active.weak_bg_fill = theme::GOLD;
            style.visuals.widgets.active.bg_stroke = egui::Stroke::new(1.0, theme::GOLD);
            style.visuals.widgets.active.fg_stroke = egui::Stroke::new(1.0, theme::GOLD_DEEP);

            style.spacing.item_spacing = egui::vec2(6.0, 5.0);
            style.spacing.button_padding = egui::vec2(9.0, 4.0);
            style.spacing.interact_size.y = 26.0;
        });

        Self {
            shared: Arc::new(Mutex::new(app::Shared::new())),
            overlay_was_open: false,
            was_focused: true,
        }
    }
}

impl eframe::App for Hexforge {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        let focused = ctx.input(|i| i.viewport().focused.unwrap_or(true));
        if focused && !self.was_focused {
            #[cfg(windows)]
            win::clear_ghost_alt();
        }
        self.was_focused = focused;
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
        if let Ok(mut shared) = self.shared.lock() {
            // Only the persisted snapshot is written: unsaved edits stay in memory.
            shared.saved.settings = shared.state.settings.clone();
            let _ = model::save(&shared.saved);
        }
    }
}

fn install_fonts(ctx: &egui::Context) {
    let mut fonts = egui::FontDefinitions::default();

    if let Ok(bytes) = std::fs::read("C:\\Windows\\Fonts\\segoeui.ttf") {
        fonts
            .font_data
            .insert("segoe".to_owned(), egui::FontData::from_owned(bytes).into());
        fonts
            .families
            .get_mut(&egui::FontFamily::Proportional)
            .map(|family| family.insert(0, "segoe".to_owned()));
    }

    let proportional = fonts
        .families
        .get(&egui::FontFamily::Proportional)
        .cloned()
        .unwrap_or_default();

    let mut bold_family = proportional.clone();
    if let Ok(bytes) = std::fs::read("C:\\Windows\\Fonts\\seguisb.ttf") {
        fonts.font_data.insert(
            "segoe_semibold".to_owned(),
            egui::FontData::from_owned(bytes).into(),
        );
        bold_family.insert(0, "segoe_semibold".to_owned());
    }
    fonts
        .families
        .insert(egui::FontFamily::Name("bold".into()), bold_family);

    ctx.set_fonts(fonts);
}

fn main() -> eframe::Result {
    let mut viewport = egui::ViewportBuilder::default()
        .with_title("Hexforge · TFT Comp Studio")
        .with_inner_size([1888.0, 993.0])
        .with_min_inner_size([1024.0, 700.0])
        .with_max_inner_size([1920.0, 1200.0])
        .with_maximized(true)
        .with_transparent(true);
    if let Some(icon) = assets::window_icon() {
        viewport = viewport.with_icon(icon);
    }
    let options = eframe::NativeOptions {
        viewport,
        ..Default::default()
    };

    eframe::run_native(
        "Hexforge · TFT Comp Studio",
        options,
        Box::new(|cc| Ok(Box::new(Hexforge::new(cc)))),
    )
}
