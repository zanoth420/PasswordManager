mod encryption;
mod keys;

pub use encryption::{
    decrypt_vault_key,
    encrypt_vault_key,
    NONCE_SIZE,
    };
pub use keys::{
    derive_wrapping_key,
    generate_salt,
    generate_vault_key,
    ARGON2_ITERATIONS,
    ARGON2_MEMORY_COST,
    ARGON2_PARALLELISM,
    KEY_SIZE,
    SALT_SIZE,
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