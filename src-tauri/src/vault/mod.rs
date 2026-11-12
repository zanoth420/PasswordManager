mod creation;

// Expose the vault creation function and its result.
pub use creation::{create_vault, CreatedVault, VaultError};