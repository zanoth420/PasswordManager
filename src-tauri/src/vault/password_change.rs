use crate::crypto::{
    ARGON2_ITERATIONS, ARGON2_MEMORY_COST, ARGON2_PARALLELISM, derive_wrapping_key,
    encrypt_vault_key, generate_salt,
};
use rusqlite::{Connection, OptionalExtension};

use super::{VaultError, unlock_vault};

/// Changes the master password without changing the vault encryption key.
pub fn change_master_password(
    connection: &mut Connection,
    vault_id: &str,
    current_password: &[u8],
    new_password: &[u8],
) -> Result<(), VaultError> {
    if new_password.is_empty() {
        return Err(VaultError::EmptyMasterPassword);
    }

    // Verify the current password and recover the existing DEK.
    let vault_key = unlock_vault(connection, vault_id, current_password)?;

    // Retrieve the existing key slot.
    let key_slot: String = connection
        .query_row(
            "SELECT key_slot FROM vault_keys WHERE vault_id = ?1",
            [vault_id],
            |row| row.get(0),
        )
        .optional()?
        .ok_or(VaultError::AuthenticationFailed)?;

    // Generate fresh password-wrapping parameters.
    let salt = generate_salt();
    let wrapping_key = derive_wrapping_key(new_password, &salt)?;

    // Wrap the SAME vault key using the new password.
    let (nonce, wrapped_key) = encrypt_vault_key(&vault_key, &wrapping_key, vault_id, &key_slot)?;

    // Update the existing key record atomically.
    let transaction = connection.transaction()?;

    let updated = transaction.execute(
        "
        UPDATE vault_keys
        SET
            salt = ?1,
            nonce = ?2,
            wrapped_key = ?3,
            argon2_memory_cost = ?4,
            argon2_iterations = ?5,
            argon2_parallelism = ?6
        WHERE vault_id = ?7 AND key_slot = ?8
        ",
        rusqlite::params![
            salt.as_slice(),
            nonce.as_slice(),
            wrapped_key,
            ARGON2_MEMORY_COST,
            ARGON2_ITERATIONS,
            ARGON2_PARALLELISM,
            vault_id,
            key_slot,
        ],
    )?;

    if updated != 1 {
        return Err(VaultError::AuthenticationFailed);
    }

    transaction.commit()?;

    Ok(())
}
