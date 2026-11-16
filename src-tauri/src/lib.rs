use rusqlite::{Connection, OptionalExtension};
use std::sync::Mutex;
use tauri::{Manager, State};
use tauri_plugin_dialog::DialogExt;
use zeroize::Zeroizing;

use rand::distributions::{Distribution, Uniform};
use rand::rngs::OsRng;
use rand::seq::SliceRandom;

use std::fs::OpenOptions;
use std::io::{Read, Write};
use std::os::windows::ffi::OsStrExt;
use std::sync::atomic::{AtomicU64, Ordering};

use state::AppState;

pub mod backup;
pub mod credentials;
pub mod crypto;
pub mod database;
pub mod state;
pub mod vault;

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
    let vault_key = crate::vault::unlock_vault(&connection, &vault_id, master_password.as_bytes())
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

/// Changes the master password of the currently unlocked vault.
#[tauri::command]
fn change_master_password(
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
    .map_err(|_| {
        "Unable to change master password. Check your current password and try again.".to_string()
    })?;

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
fn get_existing_vault(state: State<'_, AppState>) -> Result<Option<String>, String> {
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
fn create_vault(state: State<'_, AppState>, master_password: String) -> Result<String, String> {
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
    let created = crate::vault::create_vault(&mut connection, master_password.as_bytes())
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

    crate::credentials::create_credential(&connection, session, &credential)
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

    crate::credentials::get_credential(&connection, session, &credential_id)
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

    crate::credentials::update_credential(&connection, session, &credential_id, &credential)
        .map_err(|_| "Unable to update credential.".to_string())
}

/// Deletes a credential belonging to the active vault.
#[tauri::command]
fn delete_credential(state: State<'_, AppState>, credential_id: String) -> Result<(), String> {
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

/// Generates a cryptographically secure password.
#[tauri::command]
fn generate_password(
    length: usize,
    include_lowercase: bool,
    include_uppercase: bool,
    include_numbers: bool,
    include_symbols: bool,
    exclude_ambiguous: bool,
) -> Result<String, String> {
    if !(8..=64).contains(&length) {
        return Err("Password length must be between 8 and 64.".into());
    }

    let lowercase: &[u8] = if exclude_ambiguous {
        b"abcdefghijkmnopqrstuvwxyz"
    } else {
        b"abcdefghijklmnopqrstuvwxyz"
    };

    let uppercase: &[u8] = if exclude_ambiguous {
        b"ABCDEFGHIJKLMNPQRSTUVWXYZ"
    } else {
        b"ABCDEFGHIJKLMNOPQRSTUVWXYZ"
    };

    let numbers: &[u8] = if exclude_ambiguous {
        b"23456789"
    } else {
        b"0123456789"
    };

    let symbols: &[u8] = b"!@#$%^&*()-_=+[]{};:,.?";

    let mut character_sets: Vec<&[u8]> = Vec::new();

    if include_lowercase {
        character_sets.push(lowercase);
    }

    if include_uppercase {
        character_sets.push(uppercase);
    }

    if include_numbers {
        character_sets.push(numbers);
    }

    if include_symbols {
        character_sets.push(symbols);
    }

    if character_sets.is_empty() {
        return Err("Select at least one character type.".into());
    }

    let all_characters: Vec<u8> = character_sets
        .iter()
        .flat_map(|set| set.iter().copied())
        .collect();

    let mut rng = OsRng;
    let mut password_bytes = Zeroizing::new(Vec::with_capacity(length));

    // Guarantee at least one character from every selected category.
    for character_set in &character_sets {
        let distribution = Uniform::from(0..character_set.len());
        password_bytes.push(character_set[distribution.sample(&mut rng)]);
    }

    // Fill the remaining positions from all enabled character categories.
    let distribution = Uniform::from(0..all_characters.len());

    while password_bytes.len() < length {
        password_bytes.push(all_characters[distribution.sample(&mut rng)]);
    }

    // Randomize the positions so the guaranteed characters aren't predictable.
    password_bytes.shuffle(&mut rng);

    // The selected character sets contain ASCII characters only.
    String::from_utf8(password_bytes.to_vec())
        .map_err(|_| "Unable to generate password.".to_string())
}

static BACKUP_TEMP_COUNTER: AtomicU64 = AtomicU64::new(0);

#[link(name = "Kernel32")]
unsafe extern "system" {
    fn MoveFileExW(existing_file_name: *const u16, new_file_name: *const u16, flags: u32) -> i32;
}

fn write_backup_atomically(destination: &std::path::Path, contents: &[u8]) -> std::io::Result<()> {
    const MOVEFILE_REPLACE_EXISTING: u32 = 0x1;
    const MOVEFILE_WRITE_THROUGH: u32 = 0x8;

    let file_name = destination
        .file_name()
        .ok_or_else(|| std::io::Error::other("Invalid backup filename"))?
        .to_string_lossy();

    let parent = destination
        .parent()
        .ok_or_else(|| std::io::Error::other("Invalid backup directory"))?;

    // Create a unique temporary file beside the destination.
    let (temp_path, mut file) = loop {
        let counter = BACKUP_TEMP_COUNTER.fetch_add(1, Ordering::Relaxed);

        let temp_path = parent.join(format!(
            ".{}.{}.{}.tmp",
            file_name,
            std::process::id(),
            counter
        ));

        match OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&temp_path)
        {
            Ok(file) => break (temp_path, file),
            Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(error) => return Err(error),
        }
    };

    // Write and flush the encrypted backup before replacing anything.
    let write_result = (|| {
        file.write_all(contents)?;
        file.sync_all()?;
        drop(file);

        let source: Vec<u16> = temp_path
            .as_os_str()
            .encode_wide()
            .chain(std::iter::once(0))
            .collect();

        let target: Vec<u16> = destination
            .as_os_str()
            .encode_wide()
            .chain(std::iter::once(0))
            .collect();

        let result = unsafe {
            MoveFileExW(
                source.as_ptr(),
                target.as_ptr(),
                MOVEFILE_REPLACE_EXISTING | MOVEFILE_WRITE_THROUGH,
            )
        };

        if result == 0 {
            return Err(std::io::Error::last_os_error());
        }

        Ok(())
    })();

    if write_result.is_err() {
        let _ = std::fs::remove_file(&temp_path);
    }

    write_result
}

/// Creates an encrypted backup of the active vault.
#[tauri::command]

async fn create_backup(
    app: tauri::AppHandle,
    state: State<'_, AppState>,
    master_password: String,
) -> Result<bool, String> {
    // Ask for the destination before doing expensive work.
    let Some(file_path) = app
        .dialog()
        .file()
        .set_title("Save Password Manager Backup")
        .set_file_name("password-manager-backup.pmbackup")
        .add_filter("Password Manager Backup", &["pmbackup"])
        .blocking_save_file()
    else {
        return Ok(false);
    };

    let path = file_path
        .into_path()
        .map_err(|_| "Invalid backup destination.".to_string())?;

    let master_password = Zeroizing::new(master_password.into_bytes());

    // Verify the password against the actual database, then snapshot it.
    let snapshot = {
        let active_session = state
            .vault_session
            .lock()
            .map_err(|_| "Vault session is unavailable".to_string())?;

        let session = active_session
            .as_ref()
            .ok_or_else(|| "Unlock the vault first.".to_string())?;

        let vault_id = session.vault_id().to_string();

        let connection = state
            .database
            .lock()
            .map_err(|_| "Database is unavailable".to_string())?;

        crate::vault::unlock_vault(&connection, &vault_id, master_password.as_slice())
            .map_err(|_| "Incorrect master password.".to_string())?;

        backup::create_database_snapshot(&connection)
            .map_err(|_| "Unable to create database snapshot.".to_string())?
    };

    // Encrypt the snapshot after releasing the database locks.
    let encrypted_backup = tauri::async_runtime::spawn_blocking(move || {
        backup::encrypt_snapshot(&snapshot, master_password.as_slice())
            .map_err(|_| "Unable to encrypt backup.".to_string())
    })
    .await
    .map_err(|_| "Backup processing failed unexpectedly.".to_string())??;

    write_backup_atomically(&path, &encrypted_backup)
        .map_err(|_| "Unable to save backup file.".to_string())?;

    Ok(true)
}

/// Restores the database from an encrypted backup.
#[tauri::command]
async fn restore_backup(
    app: tauri::AppHandle,
    state: State<'_, AppState>,
    master_password: String,
) -> Result<bool, String> {
    // Ask the user to select a backup file.
    let Some(file_path) = app
        .dialog()
        .file()
        .set_title("Restore Password Manager Backup")
        .add_filter("Password Manager Backup", &["pmbackup"])
        .blocking_pick_file()
    else {
        return Ok(false);
    };

    let path = file_path
        .into_path()
        .map_err(|_| "Invalid backup file.".to_string())?;

    let master_password = Zeroizing::new(master_password.into_bytes());

    // Read and decrypt the backup outside the database locks.
    let snapshot = tauri::async_runtime::spawn_blocking(move || {
        let file = std::fs::File::open(&path)
            .map_err(|_| "Unable to read the selected backup file.".to_string())?;

        if !file
            .metadata()
            .map_err(|_| "Unable to read the selected backup file.".to_string())?
            .is_file()
        {
            return Err("The selected backup is not a file.".to_string());
        }

        let mut encrypted_backup = Vec::new();

        file.take(backup::MAX_BACKUP_SIZE as u64 + 1)
            .read_to_end(&mut encrypted_backup)
            .map_err(|_| "Unable to read the selected backup file.".to_string())?;

        if encrypted_backup.len() > backup::MAX_BACKUP_SIZE {
            return Err("The selected backup is too large.".to_string());
        }
        backup::decrypt_snapshot(&encrypted_backup, master_password.as_slice())
            .map_err(|error| format!("Backup restore error: {error:?}"))
    })
    .await
    .map_err(|_| "Backup processing failed unexpectedly.".to_string())??;

    // Keep the session lock for the entire restore operation.
    // This prevents another command from unlocking the vault mid-restore.
    let active_session = state
        .vault_session
        .lock()
        .map_err(|_| "Vault session is unavailable".to_string())?;

    if active_session.is_some() {
        return Err("Lock the vault before restoring a backup.".into());
    }

    let mut connection_guard = state
        .database
        .lock()
        .map_err(|_| "Database is unavailable".to_string())?;

    // Resolve the same database path used by open_database().
    let app_data_dir = app
        .path()
        .app_data_dir()
        .map_err(|_| "Unable to locate the application data directory.".to_string())?;

    let database_path = app_data_dir.join("password_manager.sqlite3");

    // Checkpoint WAL and switch to DELETE mode before closing SQLite.
    let (busy, _, _): (i64, i64, i64) = connection_guard
        .query_row("PRAGMA wal_checkpoint(TRUNCATE)", [], |row| {
            Ok((row.get(0)?, row.get(1)?, row.get(2)?))
        })
        .map_err(|_| "Unable to prepare the database for restoration.".to_string())?;

    if busy != 0 {
        return Err("The database is busy. Close other database operations and try again.".into());
    }

    let journal_mode: String = connection_guard
        .query_row("PRAGMA journal_mode = DELETE", [], |row| row.get(0))
        .map_err(|_| "Unable to prepare the database for restoration.".to_string())?;

    if !journal_mode.eq_ignore_ascii_case("delete") {
        return Err("Unable to safely close the database for restoration.".into());
    }

    // Replace the guarded connection with a temporary in-memory connection.
    // This lets us consume and close the original SQLite connection.
    let placeholder = Connection::open_in_memory()
        .map_err(|_| "Unable to prepare the database connection.".to_string())?;

    let old_connection = std::mem::replace(&mut *connection_guard, placeholder);

    if let Err((old_connection, _error)) = old_connection.close() {
        *connection_guard = old_connection;
        return Err("Unable to close the current database.".into());
    }

    // Install the validated snapshot while preserving the old database.
    let recovery_path = match backup::replace_database_file(&database_path, &snapshot) {
        Ok(path) => path,

        Err(error @ backup::BackupError::RestoreRollback { .. }) => {
            return Err(format!(
                "Critical restore failure: {error}. \
             The original database recovery copy may still exist in: {}. \
             Do not restart the application until recovery is checked.",
                app_data_dir.display()
            ));
        }

        Err(error) => match database::open_database(&app) {
            Ok(connection) => {
                *connection_guard = connection;
                return Err(format!("Database restoration failed: {error}"));
            }
            Err(reopen_error) => {
                return Err(format!(
                    "Database restoration failed: {error}. \
                 The original database could not be reopened: {reopen_error}"
                ));
            }
        },
    };
    // Open the restored database using the normal SQLite configuration.
    match database::open_database(&app) {
        Ok(connection) => {
            *connection_guard = connection;

            // Keep the recovery file until the restore has been verified
            // and the user has a chance to confirm everything is present.
            Ok(true)
        }
        Err(reopen_error) => {
            // The restored database could not be opened.
            // Roll back to the previous database.
            if let Err(rollback_error) =
                backup::rollback_database_file(&database_path, &recovery_path)
            {
                return Err(format!(
                    "The restored database could not be opened: {reopen_error}. \
                     Automatic rollback failed: {rollback_error}. \
                     Recovery copy: {}",
                    recovery_path.display()
                ));
            }

            // Reopen the original database after successful rollback.
            match database::open_database(&app) {
                Ok(connection) => {
                    *connection_guard = connection;

                    Err(format!(
                        "Restoration failed, but the original database was recovered: \
                         {reopen_error}"
                    ))
                }
                Err(recovery_error) => Err(format!(
                    "Restoration failed: {reopen_error}. \
                     The original database was restored on disk, \
                     but could not be reopened: {recovery_error}"
                )),
            }
        }
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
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
            unlock_vault,
            lock_vault,
            change_master_password,
            create_vault,
            get_existing_vault,
            is_vault_unlocked,
            create_credential,
            list_credentials,
            get_credential,
            update_credential,
            delete_credential,
            create_backup,
            restore_backup,
            generate_password,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
