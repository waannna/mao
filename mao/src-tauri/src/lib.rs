//! Core modules
pub mod commands;
pub mod character;
pub mod ai;
pub mod memory;
pub mod interaction;
pub mod settings;
pub mod utils;
pub mod overlay;

use tauri::Manager;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![
            commands::ping,
            commands::get_version,
            commands::window_control,
            commands::character_spawn,
            commands::character_move,
            commands::character_set_state,
            commands::character_get_bounds,
            commands::ai_chat,
            commands::ai_list_models,
            commands::ai_set_provider,
            commands::settings_get,
            commands::settings_set,
            commands::interaction_get_config,
            commands::interaction_set_config,
        ])
        .setup(|app| {
            // Initialize overlay window after app starts
            let handle = app.handle().clone();
            if let Err(e) = overlay::init_overlay_window(&handle) {
                eprintln!("Failed to initialize overlay window: {}", e);
            }
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}