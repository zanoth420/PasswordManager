use rusqlite::backup::Backup;
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::os::windows::ffi::OsStrExt;
use std::path::{Path, PathBuf};
use std::ptr::NonNull;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

use crate::vault::unlock_vault;
use chacha20poly1305::{
    XChaCha20Poly1305, XNonce,
    aead::{Aead, KeyInit, Payload},
};
use rand::{RngCore, rngs::OsRng};
use rusqlite::{Connection, OptionalExtension, serialize::OwnedData};
use zeroize::Zeroizing;

use crate::crypto::{
    ARGON2_256_MIB_T4, Argon2Params, CURRENT_ARGON2_PARAMS, NONCE_SIZE, SALT_SIZE,
    derive_wrapping_key, generate_salt,
};

const MAGIC: &[u8; 8] = b"PMBACKUP";

// Version 1 header: MAGIC | version | salt | nonce.
// Argon2 settings were not stored; every v1 backup made since commit
// c63d5cb used 256 MiB, t=4, p=1. Still readable, no longer written.
const VERSION_1: u16 = 1;
const V1_HEADER_SIZE: usize = 8 + 2 + SALT_SIZE + NONCE_SIZE;
const V1_ARGON2_PARAMS: Argon2Params = ARGON2_256_MIB_T4;

// Version 2 header: MAGIC | version | memory | iterations | parallelism |
// salt | nonce, with the integers as big-endian u32. The whole header,
// including the Argon2 settings, is authenticated as AAD.
const VERSION_2: u16 = 2;
const V2_HEADER_SIZE: usize = 8 + 2 + 4 + 4 + 4 + SALT_SIZE + NONCE_SIZE;

const AUTH_TAG_SIZE: usize = 16;
pub const MAX_BACKUP_SIZE: usize = 512 * 1024 * 1024;

#[derive(Debug, thiserror::Error)]
pub enum BackupError {
    #[error("Invalid backup password")]
    InvalidPassword,

    #[error("Snapshot deserialization failed: {0}")]
    SnapshotDeserialization(String),

    #[error("File operation failed: {0}")]
    Io(#[from] std::io::Error),

    #[error(
        "Database replacement failed and rollback also failed. Replacement: {replacement}. Rollback: {rollback}"
    )]
    RestoreRollback {
        replacement: String,
        rollback: String,
    },

    #[error("Invalid backup format")]
    InvalidFormat,

    #[error("Backup is too large")]
    TooLarge,

    #[error("Backup does not contain a valid database")]
    InvalidDatabase,

    #[error("Backup was created by a newer version of the application")]
    UnsupportedSchemaVersion,

    #[error("Backup authentication failed")]
    Authentication,

    #[error("Unable to create database snapshot")]
    DatabaseSnapshot,

    #[error("Backup encryption failed")]
    Encryption,
}

/// Converts a WAL-format SQLite image to rollback-journal format.
///
/// SQLite's deserialize API cannot safely operate on a WAL-format image.
fn normalize_snapshot_header(snapshot: &mut [u8]) -> Result<(), BackupError> {
    if snapshot.len() < 100 || &snapshot[..16] != b"SQLite format 3\0" {
        return Err(BackupError::InvalidDatabase);
    }

    snapshot[18] = 1;
    snapshot[19] = 1;

    Ok(())
}
/// Creates a consistent in-memory SQLite snapshot.
pub fn create_database_snapshot(source: &Connection) -> Result<Zeroizing<Vec<u8>>, BackupError> {
    let mut destination =
        Connection::open_in_memory().map_err(|_| BackupError::DatabaseSnapshot)?;

    // Copy the source database into the in-memory destination.
    {
        let backup =
            Backup::new(source, &mut destination).map_err(|_| BackupError::DatabaseSnapshot)?;

        backup
            .run_to_completion(5, Duration::from_millis(50), None)
            .map_err(|_| BackupError::DatabaseSnapshot)?;
    }

    // Normalize the snapshot for standalone in-memory use.
    destination
        .execute_batch("PRAGMA journal_mode = MEMORY;")
        .map_err(|_| BackupError::DatabaseSnapshot)?;

    // Serialize the completed snapshot.
    // Serialize the completed snapshot.
    // Serialize and normalize the completed snapshot.
    let serialized = destination
        .serialize(rusqlite::MAIN_DB)
        .map_err(|_| BackupError::DatabaseSnapshot)?;

    let mut snapshot = serialized.to_vec();

    normalize_snapshot_header(&mut snapshot)?;

    Ok(Zeroizing::new(snapshot))
}

/// Encrypts a serialized SQLite snapshot into a .pmbackup file.
pub fn encrypt_snapshot(snapshot: &[u8], master_password: &[u8]) -> Result<Vec<u8>, BackupError> {
    if master_password.is_empty() {
        return Err(BackupError::InvalidPassword);
    }

    if snapshot.len() > MAX_BACKUP_SIZE - V2_HEADER_SIZE - AUTH_TAG_SIZE {
        return Err(BackupError::TooLarge);
    }

    let settings = CURRENT_ARGON2_PARAMS;

    let salt = generate_salt();
    let mut nonce = [0u8; NONCE_SIZE];
    OsRng.fill_bytes(&mut nonce);

    let key = derive_wrapping_key(master_password, &salt, &settings)
        .map_err(|_| BackupError::Encryption)?;

    let cipher = XChaCha20Poly1305::new_from_slice(&*key).map_err(|_| BackupError::Encryption)?;

    let mut header = Vec::with_capacity(V2_HEADER_SIZE);
    header.extend_from_slice(MAGIC);
    header.extend_from_slice(&VERSION_2.to_be_bytes());
    header.extend_from_slice(&settings.memory_cost.to_be_bytes());
    header.extend_from_slice(&settings.iterations.to_be_bytes());
    header.extend_from_slice(&settings.parallelism.to_be_bytes());
    header.extend_from_slice(&salt);
    header.extend_from_slice(&nonce);

    let ciphertext = cipher
        .encrypt(
            XNonce::from_slice(&nonce),
            Payload {
                msg: snapshot,
                aad: &header,
            },
        )
        .map_err(|_| BackupError::Encryption)?;

    let mut backup = Vec::with_capacity(header.len() + ciphertext.len());
    backup.extend_from_slice(&header);
    backup.extend_from_slice(&ciphertext);

    Ok(backup)
}

/// Decrypts and validates a database backup.
pub fn decrypt_snapshot(
    backup: &[u8],
    master_password: &[u8],
) -> Result<Zeroizing<Vec<u8>>, BackupError> {
    if master_password.is_empty() {
        return Err(BackupError::InvalidPassword);
    }

    // Reject oversized files before performing expensive key derivation.
    if backup.len() > MAX_BACKUP_SIZE {
        return Err(BackupError::TooLarge);
    }

    if backup.len() < 10 || &backup[..8] != MAGIC {
        return Err(BackupError::InvalidFormat);
    }

    // Reads a big-endian u32 from the header.
    let read_u32 = |offset: usize| -> Result<u32, BackupError> {
        let bytes: [u8; 4] = backup
            .get(offset..offset + 4)
            .and_then(|slice| slice.try_into().ok())
            .ok_or(BackupError::InvalidFormat)?;

        Ok(u32::from_be_bytes(bytes))
    };

    let (header_size, settings) = match u16::from_be_bytes([backup[8], backup[9]]) {
        VERSION_1 => (V1_HEADER_SIZE, V1_ARGON2_PARAMS),
        VERSION_2 => (
            V2_HEADER_SIZE,
            Argon2Params {
                memory_cost: read_u32(10)?,
                iterations: read_u32(14)?,
                parallelism: read_u32(18)?,
            },
        ),
        _ => return Err(BackupError::InvalidFormat),
    };

    // Reject unsupported settings before the expensive key derivation.
    if !settings.is_supported() {
        return Err(BackupError::InvalidFormat);
    }

    if backup.len() < header_size + AUTH_TAG_SIZE {
        return Err(BackupError::InvalidFormat);
    }

    let header = &backup[..header_size];

    // Both versions end the header with the salt followed by the nonce.
    let salt_start = header_size - SALT_SIZE - NONCE_SIZE;

    let salt: [u8; SALT_SIZE] = header[salt_start..salt_start + SALT_SIZE]
        .try_into()
        .map_err(|_| BackupError::InvalidFormat)?;

    let nonce: [u8; NONCE_SIZE] = header[salt_start + SALT_SIZE..header_size]
        .try_into()
        .map_err(|_| BackupError::InvalidFormat)?;

    let key = derive_wrapping_key(master_password, &salt, &settings)
        .map_err(|_| BackupError::Authentication)?;

    let cipher =
        XChaCha20Poly1305::new_from_slice(&*key).map_err(|_| BackupError::Authentication)?;

    let plaintext = cipher
        .decrypt(
            XNonce::from_slice(&nonce),
            Payload {
                msg: &backup[header_size..],
                aad: header,
            },
        )
        .map_err(|_| BackupError::Authentication)?;

    let mut snapshot = Zeroizing::new(plaintext);

    normalize_snapshot_header(&mut snapshot)?;

    validate_snapshot(&snapshot, Some(master_password))?;

    Ok(snapshot)
}

/// Verifies the master password against the vault contained in the snapshot.
/// Verifies the master password against the vault contained in the snapshot.
/// Checks that decrypted bytes contain a healthy password-manager database.

/// Checks that decrypted bytes contain a healthy password-manager database
/// with the expected schema.
fn validate_snapshot(snapshot: &[u8], master_password: Option<&[u8]>) -> Result<(), BackupError> {
    let mut connection = Connection::open_in_memory().map_err(|_| BackupError::InvalidDatabase)?;

    let size: rusqlite::ffi::sqlite3_uint64 = snapshot
        .len()
        .try_into()
        .map_err(|_| BackupError::InvalidDatabase)?;

    // SQLite requires this allocation to use its own allocator.
    let raw_ptr = unsafe { rusqlite::ffi::sqlite3_malloc64(size) }.cast::<u8>();

    let ptr = NonNull::new(raw_ptr).ok_or(BackupError::InvalidDatabase)?;

    unsafe {
        std::ptr::copy_nonoverlapping(snapshot.as_ptr(), ptr.as_ptr(), snapshot.len());
    }

    // OwnedData releases this allocation through SQLite's allocator.
    let data = unsafe { OwnedData::from_raw_nonnull(ptr, snapshot.len()) };

    connection
        .deserialize(rusqlite::MAIN_DB, data, false)
        .map_err(|error| BackupError::SnapshotDeserialization(format!("{error:?}")))?;

    // Verify SQLite database integrity.
    let integrity: String = connection
        .query_row("PRAGMA quick_check", [], |row| row.get(0))
        .map_err(|error| {
            BackupError::SnapshotDeserialization(format!("quick_check failed: {error:?}"))
        })?;

    if integrity != "ok" {
        return Err(BackupError::SnapshotDeserialization(format!(
            "quick_check returned: {integrity}"
        )));
    }

    // Reject databases from a newer schema before checking their structure.
    // Older versions are accepted and upgraded after installation.
    match crate::database::schema_version(&connection) {
        Ok(version) if version <= crate::database::SCHEMA_VERSION => {}
        Ok(_) | Err(crate::database::DatabaseError::UnsupportedSchemaVersion(_)) => {
            return Err(BackupError::UnsupportedSchemaVersion);
        }
        Err(_) => return Err(BackupError::InvalidDatabase),
    }

    // Verify the expected columns in each required table.
    let required_schema: [(&str, &[&str]); 3] = [
        ("vaults", &["id", "created_at"]),
        (
            "vault_keys",
            &[
                "id",
                "vault_id",
                "key_slot",
                "salt",
                "nonce",
                "wrapped_key",
                "argon2_memory_cost",
                "argon2_iterations",
                "argon2_parallelism",
                "created_at",
            ],
        ),
        (
            "credentials",
            &[
                "id",
                "vault_id",
                "encrypted_data",
                "nonce",
                "created_at",
                "updated_at",
            ],
        ),
    ];

    for (table, expected_columns) in required_schema {
        let query = format!("PRAGMA table_info({table})");

        let mut statement = connection
            .prepare(&query)
            .map_err(|_| BackupError::InvalidDatabase)?;

        let columns: Vec<String> = statement
            .query_map([], |row| row.get(1))
            .map_err(|_| BackupError::InvalidDatabase)?
            .collect::<Result<Vec<_>, _>>()
            .map_err(|_| BackupError::InvalidDatabase)?;

        if expected_columns
            .iter()
            .any(|expected| !columns.iter().any(|actual| actual == expected))
        {
            return Err(BackupError::InvalidDatabase);
        }
    }

    // Reject records with broken foreign-key references.
    let mut statement = connection
        .prepare("PRAGMA foreign_key_check")
        .map_err(|_| BackupError::InvalidDatabase)?;

    let mut rows = statement
        .query([])
        .map_err(|_| BackupError::InvalidDatabase)?;

    if rows
        .next()
        .map_err(|_| BackupError::InvalidDatabase)?
        .is_some()
    {
        return Err(BackupError::InvalidDatabase);
    }

    // Verify that the supplied password actually unlocks the vault
    // contained in this snapshot.
    if let Some(master_password) = master_password {
        let vault_id: String = connection
            .query_row("SELECT id FROM vaults LIMIT 1", [], |row| row.get(0))
            .optional()
            .map_err(|_| BackupError::InvalidDatabase)?
            .ok_or(BackupError::InvalidDatabase)?;

        unlock_vault(&connection, &vault_id, master_password)
            .map_err(|_| BackupError::Authentication)?;
    }

    Ok(())
}

static BACKUP_TEMP_COUNTER: AtomicU64 = AtomicU64::new(0);

#[link(name = "Kernel32")]
unsafe extern "system" {
    fn MoveFileExW(existing_file_name: *const u16, new_file_name: *const u16, flags: u32) -> i32;
}

/// Writes an encrypted backup to a temporary file beside the destination,
/// flushes it, then atomically moves it into place.
pub fn write_backup_atomically(
    destination: &std::path::Path,
    contents: &[u8],
) -> std::io::Result<()> {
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

static RESTORE_TEMP_COUNTER: AtomicU64 = AtomicU64::new(0);

/// Replaces an existing database with a validated snapshot.
///
/// The caller must close the existing SQLite connection before calling
/// this function. The previous database is preserved as a recovery file.
pub fn replace_database_file(
    database_path: &Path,
    snapshot: &[u8],
) -> Result<PathBuf, BackupError> {
    // Never install a database that hasn't passed validation.
    validate_snapshot(snapshot, None)?;

    let parent = database_path.parent().ok_or(BackupError::InvalidDatabase)?;

    if !database_path.is_file() {
        return Err(BackupError::InvalidDatabase);
    }

    let file_name = database_path
        .file_name()
        .ok_or(BackupError::InvalidDatabase)?
        .to_string_lossy();

    // Write the complete snapshot to a unique temporary file first.
    let (temp_path, mut temp_file) = loop {
        let counter = RESTORE_TEMP_COUNTER.fetch_add(1, Ordering::Relaxed);

        let candidate = parent.join(format!(
            ".{file_name}.restore.{}.{}.tmp",
            std::process::id(),
            counter
        ));

        match OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&candidate)
        {
            Ok(file) => break (candidate, file),
            Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(error) => return Err(BackupError::Io(error)),
        }
    };

    let write_result = (|| {
        temp_file.write_all(snapshot)?;
        temp_file.sync_all()?;
        drop(temp_file);

        // Preserve the original database under a unique recovery filename.
        let recovery_path = loop {
            let counter = RESTORE_TEMP_COUNTER.fetch_add(1, Ordering::Relaxed);

            let candidate = parent.join(format!(
                ".{file_name}.recovery.{}.{}.sqlite3",
                std::process::id(),
                counter
            ));

            if !candidate.exists() {
                break candidate;
            }
        };

        fs::rename(database_path, &recovery_path)?;

        // Install the new database.
        if let Err(replacement_error) = fs::rename(&temp_path, database_path) {
            // If installation fails, put the original database back.
            return match fs::rename(&recovery_path, database_path) {
                Ok(()) => Err(BackupError::Io(replacement_error)),
                Err(rollback_error) => Err(BackupError::RestoreRollback {
                    replacement: replacement_error.to_string(),
                    rollback: rollback_error.to_string(),
                }),
            };
        }

        Ok(recovery_path)
    })();

    if write_result.is_err() {
        let _ = fs::remove_file(&temp_path);
    }

    write_result
}

/// Restores the previous database after a failed restore attempt.
///
/// The caller must ensure no SQLite connection is open to either file.
pub fn rollback_database_file(
    database_path: &Path,
    recovery_path: &Path,
) -> Result<(), BackupError> {
    if !recovery_path.is_file() {
        return Err(BackupError::InvalidDatabase);
    }

    let parent = database_path.parent().ok_or(BackupError::InvalidDatabase)?;

    let file_name = database_path
        .file_name()
        .ok_or(BackupError::InvalidDatabase)?
        .to_string_lossy();

    // Move the failed restored database out of the way.
    let failed_path = loop {
        let counter = RESTORE_TEMP_COUNTER.fetch_add(1, Ordering::Relaxed);

        let candidate = parent.join(format!(
            ".{file_name}.failed.{}.{}.sqlite3",
            std::process::id(),
            counter
        ));

        if !candidate.exists() {
            break candidate;
        }
    };

    if database_path.exists() {
        fs::rename(database_path, &failed_path)?;
    }

    // Put the previous database back.
    if let Err(rollback_error) = fs::rename(recovery_path, database_path) {
        // Try to put the failed database back if rollback itself fails.
        if failed_path.exists() {
            if let Err(recovery_error) = fs::rename(&failed_path, database_path) {
                return Err(BackupError::RestoreRollback {
                    replacement: rollback_error.to_string(),
                    rollback: recovery_error.to_string(),
                });
            }
        }

        return Err(BackupError::Io(rollback_error));
    }

    // The old database is back. Remove the failed restored database.
    if failed_path.exists() {
        fs::remove_file(failed_path)?;
    }

    Ok(())
}
