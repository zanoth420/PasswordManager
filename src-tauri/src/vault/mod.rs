mod creation;
mod password_change;
mod unlocking;

pub use creation::{CreatedVault, VaultError, create_vault};
pub use password_change::change_master_password;
pub use unlocking::unlock_vault;
