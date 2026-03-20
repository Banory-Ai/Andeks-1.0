// Prevents additional console window on Windows in release
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use tauri::Manager;

mod commands;
mod error;
mod models;
mod state;
mod watcher;

use state::AppState;

fn main() {
    tauri::Builder::default()
        .manage(AppState::default())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_fs::init())
        .plugin(tauri_plugin_shell::init())
        .plugin(tauri_plugin_notification::init())
        .invoke_handler(tauri::generate_handler![
            // Search
            commands::search::search,
            commands::search::get_search_suggestions,
            // Index
            commands::index::load_index,
            commands::index::create_index_from_folder,
            commands::index::sync_folder,
            commands::index::consolidate_index,
            // Documents
            commands::documents::import_files,
            commands::documents::delete_document,
            commands::documents::list_documents,
            commands::documents::open_document,
            // Stats
            commands::stats::get_index_stats,
            // Watcher
            commands::watcher::start_watcher,
            commands::watcher::stop_watcher,
            commands::watcher::is_watcher_running,
            // Config
            commands::config::get_config,
            commands::config::save_config,
        ])
        .setup(|app| {
            #[cfg(debug_assertions)]
            {
                let window = app.get_webview_window("main").unwrap();
                window.open_devtools();
            }
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
