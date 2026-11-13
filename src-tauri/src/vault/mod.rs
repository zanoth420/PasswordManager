mod creation;
mod unlocking;

pub use creation::{CreatedVault, VaultError, create_vault};
pub use unlocking::unlock_vault;
