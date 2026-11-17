use std::fs;
use std::time::Duration;

use rusqlite::Connection;
use tauri::Manager;

#[derive(Debug, thiserror::Error)]
pub enum DatabaseError {
    #[error("Failed to resolve application data directory: {0}")]
    AppDataDir(String),

    #[error("Failed to create application data directory: {0}")]
    Io(#[from] std::io::Error),

    #[error("SQLite error: {0}")]
    Sqlite(#[from] rusqlite::Error),

    #[error("Database schema version {0} is not supported by this version of the application")]
    UnsupportedSchemaVersion(i64),
}

pub fn open_database(app: &tauri::AppHandle) -> Result<Connection, DatabaseError> {
    // Get the operating-system application data directory.
    let app_data_dir = app
        .path()
        .app_data_dir()
        .map_err(|error| DatabaseError::AppDataDir(error.to_string()))?;

    // Ensure the directory exists.
    fs::create_dir_all(&app_data_dir)?;

    // Store the database outside the project directory.
    let database_path = app_data_dir.join("password_manager.sqlite3");

    // Open or create the database.
    let connection = Connection::open(database_path)?;

    // Wait up to five seconds if another operation is using the database.
    connection.busy_timeout(Duration::from_secs(5))?;

    // Configure SQLite.
    connection.execute_batch(
        "
        PRAGMA foreign_keys = ON;
        PRAGMA journal_mode = WAL;
        PRAGMA synchronous = FULL;
        PRAGMA secure_delete = ON;
        PRAGMA temp_store = MEMORY;
        ",
    )?;

    Ok(connection)
}
