
use std::sync::Mutex;
use rusqlite::OptionalExtension;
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

/// Returns the existing vault ID, or None if no vault has been created.
#[tauri::command]
fn get_existing_vault(
    state: State<'_, AppState>,
) -> Result<Option<String>, String> {
    let connection = state
        .database
        .lock()
        .map_err(|_| "Database is unavailable".to_string())?;

    connection
        .query_row(
            "SELECT id FROM vaults ORDER BY created_at ASC LIMIT 1",
            [],
            |row| row.get(0),
        )
        .optional()
        .map_err(|_| "Unable to check for an existing vault.".to_string())
}

/// Creates the first vault and immediately unlocks it.
#[tauri::command]
fn create_vault(
    state: State<'_, AppState>,
    master_password: String,
) -> Result<String, String> {
    // Keep the password in a zeroizing buffer for this operation.
    let master_password = Zeroizing::new(master_password);

    // Follow the same lock order used by the other vault commands.
    let mut active_session = state
        .vault_session
        .lock()
        .map_err(|_| "Vault session is unavailable".to_string())?;

    if active_session.is_some() {
        return Err("A vault is already unlocked.".into());
    }

    let mut connection = state
        .database
        .lock()
        .map_err(|_| "Database is unavailable".to_string())?;

    // This initial version supports one vault in the application UI.
    let existing_vault: Option<String> = connection
        .query_row(
            "SELECT id FROM vaults LIMIT 1",
            [],
            |row| row.get(0),
        )
        .optional()
        .map_err(|_| "Unable to check existing vault.".to_string())?;

    if existing_vault.is_some() {
        return Err("A vault already exists. Unlock it instead.".into());
    }

    // Create the vault and receive its generated encryption key.
    let created = crate::vault::create_vault(
        &mut connection,
        master_password.as_bytes(),
    )
    .map_err(|_| "Unable to create vault.".to_string())?;

    let vault_id = created.vault_id.clone();

    // Keep the encryption key inside the Rust session.
    *active_session = Some(state::VaultSession::new(
        created.vault_id,
        created.vault_key,
    ));

    // Only the vault ID is returned to React.
    Ok(vault_id)
}

/// Creates a new encrypted credential in the active vault.
#[tauri::command]
fn create_credential(
    state: State<'_, AppState>,
    credential: credentials::Credential,
) -> Result<String, String> {
    // Always acquire locks in this order: session, then database.
    let active_session = state
        .vault_session
        .lock()
        .map_err(|_| "Vault session is unavailable".to_string())?;

    let session = active_session
        .as_ref()
        .ok_or_else(|| "Unlock the vault first.".to_string())?;

    let connection = state
        .database
        .lock()
        .map_err(|_| "Database is unavailable".to_string())?;

    crate::credentials::create_credential(
        &connection,
        session,
        &credential,
    )
    .map_err(|_| "Unable to save credential.".to_string())
}

/// Returns safe summaries for the active vault.
/// Passwords and notes are not included.
#[tauri::command]
fn list_credentials(
    state: State<'_, AppState>,
) -> Result<Vec<credentials::CredentialSummary>, String> {
    let active_session = state
        .vault_session
        .lock()
        .map_err(|_| "Vault session is unavailable".to_string())?;

    let session = active_session
        .as_ref()
        .ok_or_else(|| "Unlock the vault first.".to_string())?;

    let connection = state
        .database
        .lock()
        .map_err(|_| "Database is unavailable".to_string())?;

    crate::credentials::list_credentials(&connection, session)
        .map_err(|_| "Unable to load credentials.".to_string())
}

/// Retrieves and decrypts one credential when it is opened.
#[tauri::command]
fn get_credential(
    state: State<'_, AppState>,
    credential_id: String,
) -> Result<credentials::Credential, String> {
    let active_session = state
        .vault_session
        .lock()
        .map_err(|_| "Vault session is unavailable".to_string())?;

    let session = active_session
        .as_ref()
        .ok_or_else(|| "Unlock the vault first.".to_string())?;

    let connection = state
        .database
        .lock()
        .map_err(|_| "Database is unavailable".to_string())?;

    crate::credentials::get_credential(
        &connection,
        session,
        &credential_id,
    )
    .map_err(|_| "Unable to retrieve credential.".to_string())
}

/// Updates and re-encrypts an existing credential.
#[tauri::command]
fn update_credential(
    state: State<'_, AppState>,
    credential_id: String,
    credential: credentials::Credential,
) -> Result<(), String> {
    let active_session = state
        .vault_session
        .lock()
        .map_err(|_| "Vault session is unavailable".to_string())?;

    let session = active_session
        .as_ref()
        .ok_or_else(|| "Unlock the vault first.".to_string())?;

    let connection = state
        .database
        .lock()
        .map_err(|_| "Database is unavailable".to_string())?;

    crate::credentials::update_credential(
        &connection,
        session,
        &credential_id,
        &credential,
    )
    .map_err(|_| "Unable to update credential.".to_string())
}

/// Deletes a credential belonging to the active vault.
#[tauri::command]
fn delete_credential(
    state: State<'_, AppState>,
    credential_id: String,
) -> Result<(), String> {
    let active_session = state
        .vault_session
        .lock()
        .map_err(|_| "Vault session is unavailable".to_string())?;

    let session = active_session
        .as_ref()
        .ok_or_else(|| "Unlock the vault first.".to_string())?;

    let connection = state
        .database
        .lock()
        .map_err(|_| "Database is unavailable".to_string())?;

    crate::credentials::delete_credential(
        &connection,
        session,
        &credential_id,
    )
    .map_err(|_| "Unable to delete credential.".to_string())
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
            create_vault,
            get_existing_vault,
            is_vault_unlocked,
            create_credential,
            list_credentials,
            get_credential,
            update_credential,
            delete_credential
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
