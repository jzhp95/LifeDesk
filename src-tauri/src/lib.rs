pub mod core;
pub mod infra;
pub mod modules;

use tauri::Manager;

use crate::core::db::open_sqlite_pool;
use crate::core::paths::DataPaths;
use crate::core::state::AppState;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            if let Some(window) = app.get_webview_window("main") {
                let _ = window.unminimize();
                let _ = window.set_focus();
            }
        }))
        .setup(|app| {
            let app_data_dir = app
                .path()
                .app_local_data_dir()
                .map_err(|e| Box::new(e) as Box<dyn std::error::Error>)?;
            let paths = DataPaths::from_root(app_data_dir)
                .map_err(|e| Box::new(e) as Box<dyn std::error::Error>)?;
            let pool = tauri::async_runtime::block_on(open_sqlite_pool(&paths.db_file))
                .map_err(|e| Box::new(e) as Box<dyn std::error::Error>)?;

            app.manage(AppState::new(paths, pool));
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            modules::accounts::commands::list_accounts,
            modules::accounts::commands::create_account,
            modules::accounts::commands::update_account,
            modules::accounts::commands::set_account_archived,
            modules::accounts::commands::adjust_account_balance,
            modules::settings::commands::get_settings,
            modules::settings::commands::update_settings,
            infra::backup::list_backups_cmd,
            infra::backup::create_backup_cmd,
            infra::backup::restore_backup_cmd,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
