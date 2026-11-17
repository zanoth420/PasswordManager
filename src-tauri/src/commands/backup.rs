use rusqlite::Connection;
use std::io::Read;
use tauri::{Manager, State};
use tauri_plugin_dialog::DialogExt;
use zeroize::Zeroizing;

use crate::backup::BackupError;
use crate::state::AppState;
use crate::{backup, database};

// User-facing messages for backup validation failures. Internal error
// details are deliberately not shown.
fn restore_error_message(error: &BackupError) -> String {
    match error {
        BackupError::InvalidPassword | BackupError::Authentication => {
            "Incorrect password, or the backup file has been modified."
        }
        BackupError::InvalidFormat => {
            "The selected file is not a supported backup. \
             It may be damaged or made by a newer version of the application."
        }
        BackupError::UnsupportedSchemaVersion => {
            "This backup was created by a newer version of the application."
        }
        BackupError::TooLarge => "The selected backup is too large.",
        BackupError::InvalidDatabase | BackupError::SnapshotDeserialization(_) => {
            "The backup does not contain a valid vault database."
        }
        _ => "Unable to restore the backup.",
    }
    .to_string()
}

/// Creates an encrypted backup of the active vault.
#[tauri::command]

pub async fn create_backup(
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

    backup::write_backup_atomically(&path, &encrypted_backup)
        .map_err(|_| "Unable to save backup file.".to_string())?;

    Ok(true)
}

/// Restores the database from an encrypted backup.
#[tauri::command]
pub async fn restore_backup(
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
            .map_err(|error| restore_error_message(&error))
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
    // Open the restored database using the normal SQLite configuration,
    // then stamp or migrate it to the current schema version. A failure in
    // either step rolls back to the previous database.
    let restored = database::open_database(&app).and_then(|connection| {
        database::initialize_schema(&connection)?;
        Ok(connection)
    });

    match restored {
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
