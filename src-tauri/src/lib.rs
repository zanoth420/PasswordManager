// Learn more about Tauri commands at https://tauri.app/develop/calling-rust/

pub mod crypto;
pub mod database;
pub mod state;
pub mod vault;

use std::sync::Mutex;
use tauri::Manager;
use state::AppState;

#[tauri::command]
fn greet(name: &str) -> String {
    format!("Hello, {}! You've been greeted from Rust!", name)
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .setup(|app| {
            let connection = database::open_database(app.handle())?;

            database::initialize_schema(&connection)?;

            app.manage(AppState {
                database: Mutex::new(connection),
            });

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![greet])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}