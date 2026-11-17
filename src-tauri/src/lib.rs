use std::sync::Mutex;
use tauri::Manager;

use state::AppState;

pub mod backup;
mod commands;
pub mod credentials;
pub mod crypto;
pub mod database;
pub mod navigation;
pub mod password_generator;
pub mod state;
pub mod vault;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(navigation::guard())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_clipboard_manager::init())
        .setup(|app| {
            let connection = database::open_database(app.handle())?;
            database::initialize_schema(&connection)?;

            app.manage(AppState {
                database: Mutex::new(connection),
                vault_session: Mutex::new(None),
            });

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::vault::unlock_vault,
            commands::vault::lock_vault,
            commands::vault::change_master_password,
            commands::vault::create_vault,
            commands::vault::get_existing_vault,
            commands::credentials::create_credential,
            commands::credentials::list_credentials,
            commands::credentials::get_credential,
            commands::credentials::update_credential,
            commands::credentials::delete_credential,
            commands::backup::create_backup,
            commands::backup::restore_backup,
            commands::generator::generate_password,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
