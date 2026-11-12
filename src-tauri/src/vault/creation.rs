
use std::time::{SystemTime, UNIX_EPOCH};

use rusqlite::{params, Connection};
use uuid::Uuid;
use zeroize::Zeroizing;

use crate::crypto::{
    derive_wrapping_key,
    encrypt_vault_key,
    generate_salt,
    generate_vault_key,
    ARGON2_ITERATIONS,
    ARGON2_MEMORY_COST,
    ARGON2_PARALLELISM,
    KEY_SIZE,
};

use crate::crypto::CryptoError;

// Errors that can occur while creating a vault.
#[derive(Debug, thiserror::Error)]
pub enum VaultError {
    #[error("Vault authentication failed")]
    AuthenticationFailed,

    #[error("Master password cannot be empty")]
    EmptyMasterPassword,

    #[error("Cryptographic operation failed: {0}")]
    Crypto(#[from] CryptoError),

    #[error("Database operation failed: {0}")]
    Database(#[from] rusqlite::Error),

    
}

// Contains the result of creating a vault.
//
// IMPORTANT: The DEK stays in Rust memory.
// Never serialize this structure or return the key to React.
pub struct CreatedVault {
    pub vault_id: String,
    pub vault_key: Zeroizing<[u8; KEY_SIZE]>,
}

// Returns the current Unix timestamp in seconds.
fn current_timestamp() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs() as i64
}

// Creates a new vault and securely stores its wrapped DEK.
pub fn create_vault(
    connection: &mut Connection,
    master_password: &[u8],
) -> Result<CreatedVault, VaultError> {

    // An empty password should never be accepted.
    if master_password.is_empty() {
        return Err(VaultError::EmptyMasterPassword);
    }

    // Every vault receives a unique random identifier.
    let vault_id = Uuid::new_v4().to_string();

    // The master password gets its own key slot.
    // This leaves room for a future recovery-key slot.
    let key_slot = "master";

    // Generate the actual key used to encrypt vault records.
    let vault_key = generate_vault_key();

    // Generate a unique salt for this vault's master password.
    let salt = generate_salt();

    // Derive a 256-bit wrapping key from the master password.
    let wrapping_key = derive_wrapping_key(master_password, &salt)?;

    // Encrypt the DEK with the wrapping key.
    // The vault ID and key slot are authenticated as AAD.
    let (nonce, wrapped_key) = encrypt_vault_key(
        &vault_key,
        &wrapping_key,
        &vault_id,
        key_slot,
    )?;

    // Generate a separate ID for the key record.
    let key_record_id = Uuid::new_v4().to_string();

    let timestamp = current_timestamp();

    // Use a transaction so the vault and its key record
    // are either both saved or neither is saved.
    let transaction = connection.transaction()?;

    // Save the vault's non-sensitive metadata.
    transaction.execute(
        "
        INSERT INTO vaults (id, created_at)
        VALUES (?1, ?2)
        ",
        params![vault_id, timestamp],
    )?;

    // Save the encrypted DEK and the information needed
    // to derive its wrapping key when the user unlocks.
    transaction.execute(
        "
        INSERT INTO vault_keys (
            id,
            vault_id,
            key_slot,
            salt,
            nonce,
            wrapped_key,
            argon2_memory_cost,
            argon2_iterations,
            argon2_parallelism,
            created_at
        )
        VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)
        ",
        params![
            key_record_id,
            vault_id,
            key_slot,
            salt.as_slice(),
            nonce.as_slice(),
            wrapped_key,
            ARGON2_MEMORY_COST,
            ARGON2_ITERATIONS,
            ARGON2_PARALLELISM,
            timestamp,
        ],
    )?;

    // Commit both inserts together.
    transaction.commit()?;

    // Return the vault ID and DEK to the Rust caller.
    // The caller will eventually place the DEK in protected
    // application session state after successful creation.
    Ok(CreatedVault {
        vault_id,
        vault_key,
    })
}
