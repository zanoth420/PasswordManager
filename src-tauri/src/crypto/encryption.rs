use chacha20poly1305::{
    aead::{Aead, KeyInit, Payload},
    XChaCha20Poly1305, XNonce,
};
use rand::{rngs::OsRng, RngCore};
use zeroize::Zeroizing;

use super::{CryptoError, KEY_SIZE};

pub const NONCE_SIZE: usize = 24;

// Bind encrypted keys to their vault and key slot.
fn build_aad(vault_id: &str, key_slot: &str) -> Vec<u8> {
    let mut aad = Vec::new();

    aad.extend_from_slice(b"PasswordManager|VaultKey|v1|");

    aad.extend_from_slice(&(vault_id.len() as u32).to_be_bytes());
    aad.extend_from_slice(vault_id.as_bytes());

    aad.extend_from_slice(&(key_slot.len() as u32).to_be_bytes());
    aad.extend_from_slice(key_slot.as_bytes());

    aad
}

// Encrypt the vault DEK using the derived wrapping key.
pub fn encrypt_vault_key(
    vault_key: &[u8; KEY_SIZE],
    wrapping_key: &[u8; KEY_SIZE],
    vault_id: &str,
    key_slot: &str,
) -> Result<([u8; NONCE_SIZE], Vec<u8>), CryptoError> {
    let cipher = XChaCha20Poly1305::new_from_slice(wrapping_key)
        .map_err(|_| CryptoError::Encryption)?;

    let mut nonce = [0u8; NONCE_SIZE];
    OsRng.fill_bytes(&mut nonce);

    let aad = build_aad(vault_id, key_slot);

    let ciphertext = cipher
        .encrypt(
            XNonce::from_slice(&nonce),
            Payload {
                msg: vault_key,
                aad: &aad,
            },
        )
        .map_err(|_| CryptoError::Encryption)?;

    Ok((nonce, ciphertext))
}

// Decrypt the vault DEK using the derived wrapping key.
pub fn decrypt_vault_key(
    ciphertext: &[u8],
    nonce: &[u8; NONCE_SIZE],
    wrapping_key: &[u8; KEY_SIZE],
    vault_id: &str,
    key_slot: &str,
) -> Result<Zeroizing<[u8; KEY_SIZE]>, CryptoError> {
    let cipher = XChaCha20Poly1305::new_from_slice(wrapping_key)
        .map_err(|_| CryptoError::Decryption)?;

    let aad = build_aad(vault_id, key_slot);

    // Keep the decrypted bytes in a zeroizing buffer.
    let plaintext = Zeroizing::new(
        cipher
            .decrypt(
                XNonce::from_slice(nonce),
                Payload {
                    msg: ciphertext,
                    aad: &aad,
                },
            )
            .map_err(|_| CryptoError::Decryption)?,
    );

    if plaintext.len() != KEY_SIZE {
        return Err(CryptoError::Decryption);
    }

    let mut vault_key = Zeroizing::new([0u8; KEY_SIZE]);
    vault_key.copy_from_slice(&plaintext);

    Ok(vault_key)
}