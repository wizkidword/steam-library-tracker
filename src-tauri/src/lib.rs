pub mod alerts;
mod commands;
pub mod config;
pub mod db;
pub mod error;
pub mod itad;
pub mod models;
pub mod steam;
pub mod sync;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_notification::init())
        .invoke_handler(tauri::generate_handler![
            commands::load_dashboard,
            commands::load_setup_status,
            commands::refresh_now,
            commands::save_setup,
            commands::search_steam_deals,
            commands::send_test_notification
        ])
        .setup(|app| {
            if cfg!(debug_assertions) {
                app.handle().plugin(
                    tauri_plugin_log::Builder::default()
                        .level(log::LevelFilter::Info)
                        .build(),
                )?;
            }
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
