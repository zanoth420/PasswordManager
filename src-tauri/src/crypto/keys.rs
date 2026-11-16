use argon2::{Algorithm, Argon2, Params, Version};
use rand::{RngCore, rngs::OsRng};
use zeroize::Zeroizing;

use super::CryptoError;

pub const KEY_SIZE: usize = 32;
pub const SALT_SIZE: usize = 16;

// Argon2id parameters chosen by the P5 benchmark (2026-11-16):
// 256 MiB, t=4, p=1 took ~0.5 s per derivation on an i7-12700H (release build).
pub const ARGON2_MEMORY_COST: u32 = 256 * 1024;
pub const ARGON2_ITERATIONS: u32 = 4;
pub const ARGON2_PARALLELISM: u32 = 1;

// Generate a cryptographically secure random vault encryption key.
pub fn generate_vault_key() -> Zeroizing<[u8; KEY_SIZE]> {
    let mut key = Zeroizing::new([0u8; KEY_SIZE]);
    OsRng.fill_bytes(&mut *key);
    key
}

// Generate a random salt for Argon2id.
pub fn generate_salt() -> [u8; SALT_SIZE] {
    let mut salt = [0u8; SALT_SIZE];
    OsRng.fill_bytes(&mut salt);
    salt
}

// Derive the wrapping key from the user's master password.
pub fn derive_wrapping_key(
    master_password: &[u8],
    salt: &[u8; SALT_SIZE],
) -> Result<Zeroizing<[u8; KEY_SIZE]>, CryptoError> {
    let params = Params::new(
        ARGON2_MEMORY_COST,
        ARGON2_ITERATIONS,
        ARGON2_PARALLELISM,
        Some(KEY_SIZE),
    )
    .map_err(|_| CryptoError::KeyDerivation)?;

    let argon2 = Argon2::new(Algorithm::Argon2id, Version::V0x13, params);

    let mut wrapping_key = Zeroizing::new([0u8; KEY_SIZE]);

    argon2
        .hash_password_into(master_password, salt, &mut *wrapping_key)
        .map_err(|_| CryptoError::KeyDerivation)?;

    Ok(wrapping_key)
}
