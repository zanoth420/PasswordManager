use zeroize::Zeroizing;

use crate::crypto::KEY_SIZE;

/// Represents an unlocked vault in Rust memory.
///
/// The encryption key is deliberately private:
/// it must never be serialized or exposed to the frontend.
pub struct VaultSession {
    vault_id: String,
    vault_key: Zeroizing<[u8; KEY_SIZE]>,
}

impl VaultSession {
    /// Creates a session using the key recovered during vault unlocking.
    pub fn new(
        vault_id: String,
        vault_key: Zeroizing<[u8; KEY_SIZE]>,
    ) -> Self {
        Self {
            vault_id,
            vault_key,
        }
    }

    /// Returns the ID of the currently unlocked vault.
    pub fn vault_id(&self) -> &str {
        &self.vault_id
    }

    /// Allows internal Rust modules to use the key for encryption.
    /// This method must never be exposed as a Tauri command.
    pub(crate) fn vault_key(&self) -> &[u8; KEY_SIZE] {
        &self.vault_key
    }
}