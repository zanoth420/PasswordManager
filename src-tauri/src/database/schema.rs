use rusqlite::Connection;

use super::DatabaseError;

pub fn initialize_schema(connection: &Connection) -> Result<(), DatabaseError> {
    connection.execute_batch(
        "
        CREATE TABLE IF NOT EXISTS vaults (
            id TEXT PRIMARY KEY,
            created_at INTEGER NOT NULL
        );

        CREATE TABLE IF NOT EXISTS vault_keys (
            id TEXT PRIMARY KEY,
            vault_id TEXT NOT NULL,
            key_slot TEXT NOT NULL,
            salt BLOB NOT NULL,
            nonce BLOB NOT NULL,
            wrapped_key BLOB NOT NULL,
            argon2_memory_cost INTEGER NOT NULL,
            argon2_iterations INTEGER NOT NULL,
            argon2_parallelism INTEGER NOT NULL,
            created_at INTEGER NOT NULL,

            FOREIGN KEY (vault_id)
                REFERENCES vaults(id)
                ON DELETE CASCADE,

            UNIQUE (vault_id, key_slot)
        );

        CREATE TABLE IF NOT EXISTS credentials (
            id TEXT PRIMARY KEY,
            vault_id TEXT NOT NULL,
            encrypted_data BLOB NOT NULL,
            nonce BLOB NOT NULL,
            created_at INTEGER NOT NULL,
            updated_at INTEGER NOT NULL,

            FOREIGN KEY (vault_id)
                REFERENCES vaults(id)
                ON DELETE CASCADE
        );

        CREATE INDEX IF NOT EXISTS idx_credentials_vault_id
            ON credentials(vault_id);
        ",
    )?;

    Ok(())
}
