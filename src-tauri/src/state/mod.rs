use std::sync::Mutex;

use rusqlite::Connection;

pub struct AppState {
    pub database: Mutex<Connection>,
}