use argon2::{Algorithm, Argon2, Params, Version};
use rand::{RngCore, rngs::OsRng};
use zeroize::Zeroizing;

use super::CryptoError;

pub const KEY_SIZE: usize = 32;
pub const SALT_SIZE: usize = 16;

/// Argon2id cost settings. They are stored with every key record and
/// backup so each one is always derived with the settings it was made with.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Argon2Params {
    /// Memory in KiB.
    pub memory_cost: u32,
    pub iterations: u32,
    pub parallelism: u32,
}

impl Argon2Params {
    /// Whether this version of the application accepts these settings.
    pub fn is_supported(&self) -> bool {
        SUPPORTED_ARGON2_PARAMS.contains(self)
    }
}

/// 64 MiB, t=3, p=1.
pub const ARGON2_64_MIB_T3: Argon2Params = Argon2Params {
    memory_cost: 64 * 1024,
    iterations: 3,
    parallelism: 1,
};

/// 256 MiB, t=4, p=1. Used for key records and backups created between
/// commit c63d5cb and the switch back to 64 MiB.
pub const ARGON2_256_MIB_T4: Argon2Params = Argon2Params {
    memory_cost: 256 * 1024,
    iterations: 4,
    parallelism: 1,
};

/// Settings for new key records and backups.
pub const CURRENT_ARGON2_PARAMS: Argon2Params = ARGON2_64_MIB_T3;

/// Every setting this version can derive with. Anything else is rejected
/// before derivation, so modified data cannot request arbitrary costs.
/// Never remove an entry while vaults or backups may still use it.
pub const SUPPORTED_ARGON2_PARAMS: &[Argon2Params] = &[ARGON2_64_MIB_T3, ARGON2_256_MIB_T4];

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
    settings: &Argon2Params,
) -> Result<Zeroizing<[u8; KEY_SIZE]>, CryptoError> {
    // Defense in depth: callers check this too, but nothing may derive
    // with settings outside the supported list.
    if !settings.is_supported() {
        return Err(CryptoError::KeyDerivation);
    }

    let params = Params::new(
        settings.memory_cost,
        settings.iterations,
        settings.parallelism,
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
