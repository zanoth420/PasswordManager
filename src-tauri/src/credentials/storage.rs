use std::time::{SystemTime, UNIX_EPOCH};

use rusqlite::{Connection, OptionalExtension, params};
use uuid::Uuid;

use crate::crypto::NONCE_SIZE;
use crate::state::VaultSession;

use super::{
    Credential, CredentialCryptoError, CredentialList, CredentialSummary, decrypt_credential,
    encrypt_credential,
};

#[derive(Debug, thiserror::Error)]
pub enum CredentialStorageError {
    #[error("Database operation failed")]
    Database(#[from] rusqlite::Error),

    #[error("Credential encryption failed")]
    Crypto(#[from] CredentialCryptoError),

    #[error("Credential was not found")]
    NotFound,

    #[error("Stored credential data is invalid")]
    InvalidRecord,
}

fn current_timestamp() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs() as i64
}

/// Creates and stores an encrypted credential.
pub fn create_credential(
    connection: &Connection,
    session: &VaultSession,
    credential: &Credential,
) -> Result<String, CredentialStorageError> {
    // Every credential receives a stable, unique identifier.
    let credential_id = Uuid::new_v4().to_string();

    // Encrypt using the active vault's DEK.
    let (nonce, encrypted_data) = encrypt_credential(
        credential,
        session.vault_key(),
        session.vault_id(),
        &credential_id,
    )?;

    let timestamp = current_timestamp();

    connection.execute(
        "
        INSERT INTO credentials (
            id, vault_id, encrypted_data, nonce,
            created_at, updated_at
        )
        VALUES (?1, ?2, ?3, ?4, ?5, ?6)
        ",
        params![
            credential_id,
            session.vault_id(),
            encrypted_data,
            nonce.as_slice(),
            timestamp,
            timestamp,
        ],
    )?;

    Ok(credential_id)
}

/// Retrieves one complete credential when it is opened.
pub fn get_credential(
    connection: &Connection,
    session: &VaultSession,
    credential_id: &str,
) -> Result<Credential, CredentialStorageError> {
    let encrypted_record = connection
        .query_row(
            "
            SELECT encrypted_data, nonce
            FROM credentials
            WHERE id = ?1 AND vault_id = ?2
            ",
            params![credential_id, session.vault_id()],
            |row| Ok((row.get::<_, Vec<u8>>(0)?, row.get::<_, Vec<u8>>(1)?)),
        )
        .optional()?
        .ok_or(CredentialStorageError::NotFound)?;

    let (encrypted_data, nonce_bytes) = encrypted_record;

    let nonce: [u8; NONCE_SIZE] = nonce_bytes
        .try_into()
        .map_err(|_| CredentialStorageError::InvalidRecord)?;

    decrypt_credential(
        &encrypted_data,
        &nonce,
        session.vault_key(),
        session.vault_id(),
        credential_id,
    )
    .map_err(Into::into)
}

/// Lists credentials without returning passwords or notes.
///
/// Records are decrypted inside Rust, but only their summaries
/// are returned to the frontend. A record that fails authentication or
/// decoding is skipped and counted, so one damaged row cannot hide the
/// rest of the vault. Database errors still fail the whole call.
pub fn list_credentials(
    connection: &Connection,
    session: &VaultSession,
) -> Result<CredentialList, CredentialStorageError> {
    let mut statement = connection.prepare(
        "
        SELECT id, encrypted_data, nonce
        FROM credentials
        WHERE vault_id = ?1
        ORDER BY updated_at DESC
        ",
    )?;

    let rows = statement.query_map([session.vault_id()], |row| {
        Ok((
            row.get::<_, String>(0)?,
            row.get::<_, Vec<u8>>(1)?,
            row.get::<_, Vec<u8>>(2)?,
        ))
    })?;

    // Collect database rows before decrypting them.
    let encrypted_records: Vec<_> = rows.collect::<Result<_, _>>()?;

    drop(statement);

    let mut summaries = Vec::with_capacity(encrypted_records.len());
    let mut unreadable_count = 0;

    for (id, encrypted_data, nonce_bytes) in encrypted_records {
        let Ok(nonce) = <[u8; NONCE_SIZE]>::try_from(nonce_bytes) else {
            unreadable_count += 1;
            continue;
        };

        let Ok(credential) = decrypt_credential(
            &encrypted_data,
            &nonce,
            session.vault_key(),
            session.vault_id(),
            &id,
        ) else {
            unreadable_count += 1;
            continue;
        };

        summaries.push(CredentialSummary {
            id,
            title: credential.title,
            website: credential.website,
            username: credential.username,
        });
    }

    Ok(CredentialList {
        credentials: summaries,
        unreadable_count,
    })
}

/// Re-encrypts and updates an existing credential.
pub fn update_credential(
    connection: &Connection,
    session: &VaultSession,
    credential_id: &str,
    credential: &Credential,
) -> Result<(), CredentialStorageError> {
    let (nonce, encrypted_data) = encrypt_credential(
        credential,
        session.vault_key(),
        session.vault_id(),
        credential_id,
    )?;

    let timestamp = current_timestamp();

    let changed = connection.execute(
        "
        UPDATE credentials
        SET encrypted_data = ?1,
            nonce = ?2,
            updated_at = ?3
        WHERE id = ?4 AND vault_id = ?5
        ",
        params![
            encrypted_data,
            nonce.as_slice(),
            timestamp,
            credential_id,
            session.vault_id(),
        ],
    )?;

    if changed == 0 {
        return Err(CredentialStorageError::NotFound);
    }

    Ok(())
}

/// Deletes a credential belonging to the active vault.
pub fn delete_credential(
    connection: &Connection,
    session: &VaultSession,
    credential_id: &str,
) -> Result<(), CredentialStorageError> {
    let deleted = connection.execute(
        "
        DELETE FROM credentials
        WHERE id = ?1 AND vault_id = ?2
        ",
        params![credential_id, session.vault_id()],
    )?;

    if deleted == 0 {
        return Err(CredentialStorageError::NotFound);
    }

    Ok(())
}
