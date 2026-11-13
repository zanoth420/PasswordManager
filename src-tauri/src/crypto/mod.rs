mod encryption;
mod keys;

pub use encryption::{NONCE_SIZE, decrypt_vault_key, encrypt_vault_key};
pub use keys::{
    ARGON2_ITERATIONS, ARGON2_MEMORY_COST, ARGON2_PARALLELISM, KEY_SIZE, SALT_SIZE,
    derive_wrapping_key, generate_salt, generate_vault_key,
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
