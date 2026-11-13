use chacha20poly1305::{
    XChaCha20Poly1305, XNonce,
    aead::{Aead, KeyInit, Payload},
};
use rand::{RngCore, rngs::OsRng};
use zeroize::Zeroizing;

use super::{Credential, MAX_SERIALIZED_CREDENTIAL_BYTES};
use crate::crypto::{KEY_SIZE, NONCE_SIZE};

const AEAD_TAG_SIZE: usize = 16;

/// Errors returned by credential encryption and decryption.
#[derive(Debug, thiserror::Error)]
pub enum CredentialCryptoError {
    #[error("Credential serialization failed")]
    Serialization,

    #[error("Credential validation failed")]
    InvalidCredential,

    #[error("Credential encryption failed")]
    Encryption,

    #[error("Credential decryption failed")]
    Decryption,
}

/// Builds authenticated metadata associated with this credential.
fn build_aad(vault_id: &str, credential_id: &str) -> Vec<u8> {
    let mut aad = Vec::new();

    aad.extend_from_slice(b"PasswordManager|Credential|v1|");

    aad.extend_from_slice(&(vault_id.len() as u64).to_be_bytes());
    aad.extend_from_slice(vault_id.as_bytes());

    aad.extend_from_slice(&(credential_id.len() as u64).to_be_bytes());
    aad.extend_from_slice(credential_id.as_bytes());

    aad
}

/// Serializes and encrypts one credential record.
pub fn encrypt_credential(
    credential: &Credential,
    vault_key: &[u8; KEY_SIZE],
    vault_id: &str,
    credential_id: &str,
) -> Result<([u8; NONCE_SIZE], Vec<u8>), CredentialCryptoError> {
    credential
        .validate()
        .map_err(|_| CredentialCryptoError::InvalidCredential)?;

    let cipher = XChaCha20Poly1305::new_from_slice(vault_key)
        .map_err(|_| CredentialCryptoError::Encryption)?;

    let plaintext = Zeroizing::new(
        serde_json::to_vec(credential).map_err(|_| CredentialCryptoError::Serialization)?,
    );

    if plaintext.len() > MAX_SERIALIZED_CREDENTIAL_BYTES {
        return Err(CredentialCryptoError::InvalidCredential);
    }

    let mut nonce = [0u8; NONCE_SIZE];
    OsRng.fill_bytes(&mut nonce);

    let aad = build_aad(vault_id, credential_id);

    let ciphertext = cipher
        .encrypt(
            XNonce::from_slice(&nonce),
            Payload {
                msg: &plaintext,
                aad: &aad,
            },
        )
        .map_err(|_| CredentialCryptoError::Encryption)?;

    Ok((nonce, ciphertext))
}

/// Authenticates, decrypts, and reconstructs one credential.
pub fn decrypt_credential(
    ciphertext: &[u8],
    nonce: &[u8; NONCE_SIZE],
    vault_key: &[u8; KEY_SIZE],
    vault_id: &str,
    credential_id: &str,
) -> Result<Credential, CredentialCryptoError> {
    if ciphertext.len() > MAX_SERIALIZED_CREDENTIAL_BYTES + AEAD_TAG_SIZE {
        return Err(CredentialCryptoError::Decryption);
    }

    let cipher = XChaCha20Poly1305::new_from_slice(vault_key)
        .map_err(|_| CredentialCryptoError::Decryption)?;

    let aad = build_aad(vault_id, credential_id);

    let plaintext = Zeroizing::new(
        cipher
            .decrypt(
                XNonce::from_slice(nonce),
                Payload {
                    msg: ciphertext,
                    aad: &aad,
                },
            )
            .map_err(|_| CredentialCryptoError::Decryption)?,
    );

    if plaintext.len() > MAX_SERIALIZED_CREDENTIAL_BYTES {
        return Err(CredentialCryptoError::Decryption);
    }

    let credential: Credential =
        serde_json::from_slice(&plaintext).map_err(|_| CredentialCryptoError::Decryption)?;

    credential
        .validate()
        .map_err(|_| CredentialCryptoError::Decryption)?;

    Ok(credential)
}
