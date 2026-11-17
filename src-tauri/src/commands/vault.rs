use rusqlite::OptionalExtension;
use tauri::State;
use zeroize::Zeroizing;

use crate::state::{self, AppState};
use crate::vault::{MIN_MASTER_PASSWORD_CHARS, VaultError};

// Shown when a new master password does not meet the minimum length.
fn password_too_short_message() -> String {
    format!("The master password must be at least {MIN_MASTER_PASSWORD_CHARS} characters.")
}

// Commands that run Argon2 key derivation use `async` so they execute on a
// background thread instead of blocking the window while deriving.

/// Unlocks a vault and keeps its encryption key in Rust memory.
#[tauri::command(async)]
pub fn unlock_vault(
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
    let vault_key = crate::vault::unlock_vault(&connection, &vault_id, master_password.as_bytes())
        .map_err(|_| "Unable to unlock vault. Check your master password.".to_string())?;

    // Store the key in the backend session. It never goes to React.
    *active_session = Some(state::VaultSession::new(vault_id, vault_key));

    Ok(())
}

/// Locks the active vault by dropping its session and encryption key.
#[tauri::command]
pub fn lock_vault(state: State<'_, AppState>) -> Result<(), String> {
    let mut active_session = state
        .vault_session
        .lock()
        .map_err(|_| "Vault session is unavailable".to_string())?;

    *active_session = None;

    Ok(())
}

/// Changes the master password of the currently unlocked vault.
#[tauri::command(async)]
pub fn change_master_password(
    state: State<'_, AppState>,
    current_password: String,
    new_password: String,
) -> Result<(), String> {
    let current_password = Zeroizing::new(current_password);
    let new_password = Zeroizing::new(new_password);

    // Follow the application's lock order: session, then database.
    let active_session = state
        .vault_session
        .lock()
        .map_err(|_| "Vault session is unavailable".to_string())?;

    let session = active_session
        .as_ref()
        .ok_or_else(|| "Unlock the vault first.".to_string())?;

    let mut connection = state
        .database
        .lock()
        .map_err(|_| "Database is unavailable".to_string())?;

    crate::vault::change_master_password(
        &mut connection,
        session.vault_id(),
        current_password.as_bytes(),
        new_password.as_bytes(),
    )
    .map_err(|error| match error {
        VaultError::EmptyMasterPassword | VaultError::MasterPasswordTooShort => {
            password_too_short_message()
        }
        _ => "Unable to change master password. Check your current password and try again."
            .to_string(),
    })?;

    Ok(())
}

/// Returns the existing vault ID, or None if no vault has been created.
#[tauri::command]
pub fn get_existing_vault(state: State<'_, AppState>) -> Result<Option<String>, String> {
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
#[tauri::command(async)]
pub fn create_vault(state: State<'_, AppState>, master_password: String) -> Result<String, String> {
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
        .query_row("SELECT id FROM vaults LIMIT 1", [], |row| row.get(0))
        .optional()
        .map_err(|_| "Unable to check existing vault.".to_string())?;

    if existing_vault.is_some() {
        return Err("A vault already exists. Unlock it instead.".into());
    }

    // Create the vault and receive its generated encryption key.
    let created = crate::vault::create_vault(&mut connection, master_password.as_bytes()).map_err(
        |error| match error {
            VaultError::EmptyMasterPassword | VaultError::MasterPasswordTooShort => {
                password_too_short_message()
            }
            _ => "Unable to create vault.".to_string(),
        },
    )?;

    let vault_id = created.vault_id.clone();

    // Keep the encryption key inside the Rust session.
    *active_session = Some(state::VaultSession::new(
        created.vault_id,
        created.vault_key,
    ));

    // Only the vault ID is returned to React.
    Ok(vault_id)
}
