#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use tauri::{Manager, WebviewUrl, WebviewWindowBuilder};

#[tauri::command]
async fn open_overlay(app: tauri::AppHandle, _comp_id: Option<String>) -> Result<(), String> {
    if let Some(existing) = app.get_webview_window("overlay") {
        let _ = existing.close();
    }

    let window = WebviewWindowBuilder::new(&app, "overlay", WebviewUrl::App("/".into()))
        .initialization_script(
            "window.HEXFORGE_OVERLAY_ONLY = true; window.addEventListener('DOMContentLoaded', function () { document.body.classList.add('overlay-route','obs-mode','desktop-overlay'); });",
        )
        .title("Hexforge Overlay")
        .inner_size(360.0, 275.0)
        .position(24.0, 24.0)
        .decorations(false)
        .transparent(true)
        .always_on_top(true)
        .skip_taskbar(true)
        .resizable(true)
        .shadow(false)
        .visible(true)
        .build()
        .map_err(|error| error.to_string())?;

    let _ = window.set_focus();
    Ok(())
}

#[tauri::command]
fn close_overlay(app: tauri::AppHandle) {
    if let Some(window) = app.get_webview_window("overlay") {
        let _ = window.close();
    }
}

#[tauri::command]
fn hide_overlay(app: tauri::AppHandle) {
    if let Some(window) = app.get_webview_window("overlay") {
        let _ = window.hide();
    }
}

#[tauri::command]
async fn toggle_overlay(app: tauri::AppHandle) -> Result<(), String> {
    if let Some(window) = app.get_webview_window("overlay") {
        let visible = window.is_visible().unwrap_or(false);
        if visible {
            let _ = window.hide();
        } else {
            let _ = window.show();
            let _ = window.set_focus();
        }
        Ok(())
    } else {
        open_overlay(app, None).await
    }
}

#[tauri::command]
fn quit_app(app: tauri::AppHandle) {
    app.exit(0);
}

fn main() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![
            open_overlay,
            close_overlay,
            hide_overlay,
            toggle_overlay,
            quit_app
        ])
        .run(tauri::generate_context!())
        .expect("error while running Hexforge");
}
