// Prevents additional console window on Windows in release mode
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod commands;
#[cfg(target_os = "windows")]
mod keymap;
#[cfg(target_os = "macos")]
mod keymap_macos;
mod tray;

use commands::InjectorState;

fn main() {
    tauri::Builder::default()
        .manage(InjectorState::new())
        .system_tray(tray::create_tray())
        .on_system_tray_event(tray::handle_tray_event)
        .invoke_handler(tauri::generate_handler![
            commands::init_injector,
            commands::inject_input,
            commands::destroy_injector,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
