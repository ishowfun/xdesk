// Prevents additional console window on Windows in release mode
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod commands;

use commands::InjectorState;

fn main() {
    tauri::Builder::default()
        .manage(InjectorState::new())
        .invoke_handler(tauri::generate_handler![
            commands::init_injector,
            commands::inject_input,
            commands::destroy_injector,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
