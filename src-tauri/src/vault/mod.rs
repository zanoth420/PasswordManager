mod creation;
mod unlocking;

pub use creation::{create_vault, CreatedVault, VaultError};
pub use unlocking::unlock_vault;
