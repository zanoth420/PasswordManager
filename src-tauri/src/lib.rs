
use std::sync::Mutex;

use tauri::{Manager, State};
use zeroize::Zeroizing;

use state::AppState;

pub mod database;
pub mod state;
pub mod crypto;
pub mod vault;
pub mod credentials;

#[tauri::command]
fn greet(name: &str) -> String {
    format!("Hello, {}! You've been greeted from Rust!", name)
}

/// Unlocks a vault and keeps its encryption key in Rust memory.
#[tauri::command]
fn unlock_vault(
    state: State<'_, AppState>,
    vault_id: String,
    master_password: String,
) -> Result<(), String> {
    // Zeroize the password buffer when this command finishes.
    let master_password = Zeroizing::new(master_password);

    // Serialize session changes so two unlock operations cannot
    // overwrite each other's active session.
    let mut active_session = state
        .vault_session
        .lock()
        .map_err(|_| "Vault session is unavailable".to_string())?;

    if active_session.is_some() {
        return Err("A vault is already unlocked. Lock it first.".into());
    }

    // Access the database to retrieve the wrapped vault key.
    let connection = state
        .database
        .lock()
        .map_err(|_| "Database is unavailable".to_string())?;

    // Verify the password and recover the encryption key.
    let vault_key = crate::vault::unlock_vault(
        &connection,
        &vault_id,
        master_password.as_bytes(),
    )
    .map_err(|_| "Unable to unlock vault. Check your master password.".to_string())?;

    // Store the key in the backend session. It never goes to React.
    *active_session = Some(state::VaultSession::new(vault_id, vault_key));

    Ok(())
}

/// Locks the active vault by dropping its session and encryption key.
#[tauri::command]
fn lock_vault(state: State<'_, AppState>) -> Result<(), String> {
    let mut active_session = state
        .vault_session
        .lock()
        .map_err(|_| "Vault session is unavailable".to_string())?;

    *active_session = None;

    Ok(())
}

/// Reports whether a vault session currently exists.
#[tauri::command]
fn is_vault_unlocked(state: State<'_, AppState>) -> Result<bool, String> {
    let active_session = state
        .vault_session
        .lock()
        .map_err(|_| "Vault session is unavailable".to_string())?;

    Ok(active_session.is_some())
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
                vault_session: Mutex::new(None),
            });

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            greet,
            unlock_vault,
            lock_vault,
            is_vault_unlocked
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
