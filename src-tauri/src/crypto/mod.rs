mod encryption;
mod keys;

pub use encryption::{NONCE_SIZE, decrypt_vault_key, encrypt_vault_key};
pub use keys::{
    ARGON2_64_MIB_T3, ARGON2_256_MIB_T4, Argon2Params, CURRENT_ARGON2_PARAMS, KEY_SIZE, SALT_SIZE,
    SUPPORTED_ARGON2_PARAMS, derive_wrapping_key, generate_salt, generate_vault_key,
};

#[derive(Debug, thiserror::Error)]
pub enum CryptoError {
    #[error("Key derivation failed")]
    KeyDerivation,

    #[error("Encryption failed")]
    Encryption,

    #[error("Decryption failed")]
    Decryption,
}
