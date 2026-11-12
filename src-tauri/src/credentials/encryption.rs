
use chacha20poly1305::{
    aead::{Aead, KeyInit, Payload},
    XChaCha20Poly1305, XNonce,
};
use rand::{rngs::OsRng, RngCore};
use zeroize::Zeroizing;

use crate::crypto::{KEY_SIZE, NONCE_SIZE};
use super::Credential;

/// Errors returned by credential encryption and decryption.
#[derive(Debug, thiserror::Error)]
pub enum CredentialCryptoError {
    #[error("Credential serialization failed")]
    Serialization,

    #[error("Credential encryption failed")]
    Encryption,

    #[error("Credential decryption failed")]
    Decryption,
}

/// Builds authenticated metadata associated with this credential.
///
/// AAD is not encrypted, but authentication ensures the ciphertext
/// cannot be moved to another vault or credential ID undetected.
fn build_aad(vault_id: &str, credential_id: &str) -> Vec<u8> {
    let mut aad = Vec::new();

    aad.extend_from_slice(b"PasswordManager|Credential|v1|");

    // Length prefixes prevent ambiguous combinations of identifiers.
    aad.extend_from_slice(&(vault_id.len() as u64).to_be_bytes());
    aad.extend_from_slice(vault_id.as_bytes());

    aad.extend_from_slice(&(credential_id.len() as u64).to_be_bytes());
    aad.extend_from_slice(credential_id.as_bytes());

    aad
}

/// Serializes and encrypts one credential record.
///
/// Returns the randomly generated nonce and encrypted data.
pub fn encrypt_credential(
    credential: &Credential,
    vault_key: &[u8; KEY_SIZE],
    vault_id: &str,
    credential_id: &str,
) -> Result<([u8; NONCE_SIZE], Vec<u8>), CredentialCryptoError> {
    let cipher = XChaCha20Poly1305::new_from_slice(vault_key)
        .map_err(|_| CredentialCryptoError::Encryption)?;

    // Convert the credential into JSON bytes before encryption.
    // Zeroizing clears this temporary serialized buffer when dropped.
    let plaintext = Zeroizing::new(
        serde_json::to_vec(credential)
            .map_err(|_| CredentialCryptoError::Serialization)?,
    );

    // Every encryption operation gets a fresh random nonce.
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
    let cipher = XChaCha20Poly1305::new_from_slice(vault_key)
        .map_err(|_| CredentialCryptoError::Decryption)?;

    let aad = build_aad(vault_id, credential_id);

    // Authentication happens during decryption.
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

    // Reconstruct the original credential from the decrypted JSON.
    serde_json::from_slice(&plaintext)
        .map_err(|_| CredentialCryptoError::Decryption)
}
