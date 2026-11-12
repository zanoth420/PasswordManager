
use rusqlite::{Connection, OptionalExtension};
use zeroize::Zeroizing;

use crate::crypto::{
    decrypt_vault_key,
    derive_wrapping_key,
    KEY_SIZE,
    SALT_SIZE,
    NONCE_SIZE,
    ARGON2_MEMORY_COST,
    ARGON2_ITERATIONS,
    ARGON2_PARALLELISM,
};

use super::VaultError;

/// Loads the wrapped key and recovers the vault's DEK.
///
/// The database connection is borrowed immutably because unlocking
/// only reads data. The returned key is zeroized when dropped.
pub fn unlock_vault(
    connection: &Connection,
    vault_id: &str,
    master_password: &[u8],
) -> Result<Zeroizing<[u8; KEY_SIZE]>, VaultError> {
    if master_password.is_empty() {
        return Err(VaultError::AuthenticationFailed);
    }

    // Load the key metadata. We don't store the master password itself.
    let key_record = connection
        .query_row(
            "
            SELECT
                key_slot,
                salt,
                nonce,
                wrapped_key,
                argon2_memory_cost,
                argon2_iterations,
                argon2_parallelism
            FROM vault_keys
            WHERE vault_id = ?1
            ",
            [vault_id],
            |row| {
                Ok((
                    row.get::<_, String>(0)?,
                    row.get::<_, Vec<u8>>(1)?,
                    row.get::<_, Vec<u8>>(2)?,
                    row.get::<_, Vec<u8>>(3)?,
                    row.get::<_, u32>(4)?,
                    row.get::<_, u32>(5)?,
                    row.get::<_, u32>(6)?,
                ))
            },
        )
        .optional()?
        .ok_or(VaultError::AuthenticationFailed)?;

    let (
        key_slot,
        salt_bytes,
        nonce_bytes,
        wrapped_key,
        memory_cost,
        iterations,
        parallelism,
    ) = key_record;

    // Reject unsupported or modified Argon2 settings.
    // This also prevents untrusted database values from requesting
    // unexpectedly expensive key derivation.
    if memory_cost != ARGON2_MEMORY_COST
        || iterations != ARGON2_ITERATIONS
        || parallelism != ARGON2_PARALLELISM
    {
        return Err(VaultError::AuthenticationFailed);
    }

    // Convert database blobs into the exact sizes expected by our crypto API.
    let salt: [u8; SALT_SIZE] = salt_bytes
        .try_into()
        .map_err(|_| VaultError::AuthenticationFailed)?;

    let nonce: [u8; NONCE_SIZE] = nonce_bytes
        .try_into()
        .map_err(|_| VaultError::AuthenticationFailed)?;

    // Recreate the wrapping key from the entered master password.
    let wrapping_key = derive_wrapping_key(master_password, &salt)
        .map_err(|_| VaultError::AuthenticationFailed)?;

    // Authentication succeeds only if the password and authenticated
    // metadata are correct.
    decrypt_vault_key(
        &wrapped_key,
        &nonce,
        &wrapping_key,
        vault_id,
        &key_slot,
    )
    .map_err(|_| VaultError::AuthenticationFailed)
}
