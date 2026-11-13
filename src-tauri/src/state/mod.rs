use rusqlite::Connection;
use std::sync::Mutex;

mod session;

pub use session::VaultSession;

pub struct AppState {
    pub database: Mutex<Connection>,

    // None means the vault is currently locked.
    // Some(session) means an unlocked vault is active.
    pub vault_session: Mutex<Option<VaultSession>>,
}
