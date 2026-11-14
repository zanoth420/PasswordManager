use rusqlite::backup::Backup;
use std::ptr::NonNull;
use std::time::Duration;

use chacha20poly1305::{
    XChaCha20Poly1305, XNonce,
    aead::{Aead, KeyInit, Payload},
};
use rand::{RngCore, rngs::OsRng};
use rusqlite::{Connection, serialize::OwnedData};
use zeroize::Zeroizing;

use crate::crypto::{NONCE_SIZE, SALT_SIZE, derive_wrapping_key, generate_salt};

const MAGIC: &[u8; 8] = b"PMBACKUP";
const VERSION: [u8; 2] = 1u16.to_be_bytes();
const HEADER_SIZE: usize = 8 + 2 + SALT_SIZE + NONCE_SIZE;
const AUTH_TAG_SIZE: usize = 16;
const MAX_BACKUP_SIZE: usize = 512 * 1024 * 1024;

#[derive(Debug, thiserror::Error)]
pub enum BackupError {
    #[error("Invalid backup password")]
    InvalidPassword,

    #[error("Snapshot deserialization failed: {0}")]
    SnapshotDeserialization(String),

    #[error("Invalid backup format")]
    InvalidFormat,

    #[error("Backup is too large")]
    TooLarge,

    #[error("Backup does not contain a valid database")]
    InvalidDatabase,

    #[error("Backup authentication failed")]
    Authentication,

    #[error("Unable to create database snapshot")]
    DatabaseSnapshot,

    #[error("Backup encryption failed")]
    Encryption,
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
    let snapshot = destination
        .serialize(rusqlite::MAIN_DB)
        .map_err(|_| BackupError::DatabaseSnapshot)?;

    Ok(Zeroizing::new(snapshot.to_vec()))
}

/// Encrypts a serialized SQLite snapshot into a .pmbackup file.
pub fn encrypt_snapshot(snapshot: &[u8], master_password: &[u8]) -> Result<Vec<u8>, BackupError> {
    if master_password.is_empty() {
        return Err(BackupError::InvalidPassword);
    }

    if snapshot.len() > MAX_BACKUP_SIZE - HEADER_SIZE - AUTH_TAG_SIZE {
        return Err(BackupError::TooLarge);
    }

    let salt = generate_salt();
    let mut nonce = [0u8; NONCE_SIZE];
    OsRng.fill_bytes(&mut nonce);

    let key = derive_wrapping_key(master_password, &salt).map_err(|_| BackupError::Encryption)?;

    let cipher = XChaCha20Poly1305::new_from_slice(&*key).map_err(|_| BackupError::Encryption)?;

    let mut header = Vec::with_capacity(HEADER_SIZE);
    header.extend_from_slice(MAGIC);
    header.extend_from_slice(&VERSION);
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

    if backup.len() < HEADER_SIZE + AUTH_TAG_SIZE {
        return Err(BackupError::InvalidFormat);
    }

    let header = &backup[..HEADER_SIZE];

    if &header[..8] != MAGIC || header[8..10] != VERSION {
        return Err(BackupError::InvalidFormat);
    }

    let salt: [u8; SALT_SIZE] = header[10..10 + SALT_SIZE]
        .try_into()
        .map_err(|_| BackupError::InvalidFormat)?;

    let nonce_start = 10 + SALT_SIZE;
    let nonce: [u8; NONCE_SIZE] = header[nonce_start..HEADER_SIZE]
        .try_into()
        .map_err(|_| BackupError::InvalidFormat)?;

    let key =
        derive_wrapping_key(master_password, &salt).map_err(|_| BackupError::Authentication)?;

    let cipher =
        XChaCha20Poly1305::new_from_slice(&*key).map_err(|_| BackupError::Authentication)?;

    let plaintext = cipher
        .decrypt(
            XNonce::from_slice(&nonce),
            Payload {
                msg: &backup[HEADER_SIZE..],
                aad: header,
            },
        )
        .map_err(|_| BackupError::Authentication)?;

    let snapshot = Zeroizing::new(plaintext);

    validate_snapshot(&snapshot)?;

    Ok(snapshot)
}

/// Verifies the master password against the vault contained in the snapshot.
/// Verifies the master password against the vault contained in the snapshot.
/// Checks that decrypted bytes contain a healthy password-manager database.
fn validate_snapshot(snapshot: &[u8]) -> Result<(), BackupError> {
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
        .map_err(|_| BackupError::InvalidDatabase)?;

    let integrity: String = connection
        .query_row("PRAGMA quick_check", [], |row| row.get(0))
        .map_err(|_| BackupError::InvalidDatabase)?;

    if integrity != "ok" {
        return Err(BackupError::InvalidDatabase);
    }

    let required_tables = ["vaults", "vault_keys", "credentials"];

    for table in required_tables {
        let exists: bool = connection
            .query_row(
                "SELECT EXISTS(
                    SELECT 1 FROM sqlite_master
                    WHERE type = 'table' AND name = ?1
                )",
                [table],
                |row| row.get(0),
            )
            .map_err(|_| BackupError::InvalidDatabase)?;

        if !exists {
            return Err(BackupError::InvalidDatabase);
        }
    }

    Ok(())
}
