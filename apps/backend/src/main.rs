mod auth;
mod commands;
mod connectors;
mod db;
mod error;
mod indexing;
mod search;
mod watcher;

use db::init_db;
use tauri::Manager;
use std::sync::Arc;
use tokio::sync::RwLock;
use watcher::WatcherManager;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .setup(|app| {
            let pool = tauri::async_runtime::block_on(init_db())?;
            app.manage(pool.clone());

            let window = Arc::new(app.get_webview_window("main").unwrap());
            let watcher_manager = tauri::async_runtime::block_on(async {
                let mut manager = WatcherManager::new(pool.clone(), window).await?;
                manager.start_all_watchers().await?;
                Ok::<_, anyhow::Error>(Arc::new(RwLock::new(manager)))
            })?;
            app.manage(watcher_manager);

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::storage::list_storage_units,
            commands::storage::create_storage_unit,
            commands::storage::update_storage_unit,
            commands::storage::delete_storage_unit,
            commands::storage::get_excluded_paths,
            commands::storage::add_excluded_path,
            commands::storage::remove_excluded_path,
            commands::indexing::start_indexing,
            commands::search::search_files,
            commands::search::get_recent_files,
            commands::search::get_folder_children,
            commands::auth::start_google_oauth,
            commands::auth::complete_google_oauth,
            commands::auth::validate_google_credentials,
            commands::auth::upload_service_account,
            commands::auth::list_google_accounts,
            commands::auth::delete_google_account,
            commands::watcher::toggle_file_watcher,
            commands::watcher::check_storage_availability,
            commands::watcher::get_watcher_status,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

fn main() {
    run();
}
