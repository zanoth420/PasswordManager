use tauri::State;

use crate::credentials;
use crate::state::AppState;

/// Creates a new encrypted credential in the active vault.
#[tauri::command]
pub fn create_credential(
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

    crate::credentials::create_credential(&connection, session, &credential)
        .map_err(|_| "Unable to save credential.".to_string())
}

/// Returns safe summaries for the active vault, plus a count of records
/// that could not be read. Passwords and notes are not included.
#[tauri::command]
pub fn list_credentials(state: State<'_, AppState>) -> Result<credentials::CredentialList, String> {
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
pub fn get_credential(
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

    crate::credentials::get_credential(&connection, session, &credential_id)
        .map_err(|_| "Unable to retrieve credential.".to_string())
}

/// Updates and re-encrypts an existing credential.
#[tauri::command]
pub fn update_credential(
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

    crate::credentials::update_credential(&connection, session, &credential_id, &credential)
        .map_err(|_| "Unable to update credential.".to_string())
}

/// Deletes a credential belonging to the active vault.
#[tauri::command]
pub fn delete_credential(state: State<'_, AppState>, credential_id: String) -> Result<(), String> {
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

    crate::credentials::delete_credential(&connection, session, &credential_id)
        .map_err(|_| "Unable to delete credential.".to_string())
}
