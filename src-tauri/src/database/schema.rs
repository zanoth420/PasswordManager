use rusqlite::Connection;

use super::DatabaseError;

/// The schema version this build of the application creates and supports.
/// Stored in SQLite's `PRAGMA user_version` header field.
pub const SCHEMA_VERSION: u32 = 1;

/// A migration: (target version, SQL that upgrades target - 1 to target).
pub type Migration = (u32, &'static str);

/// Ordered schema migrations, starting at version 2.
///
/// Rules:
/// - Each entry upgrades exactly one version; numbers are consecutive.
/// - Never edit a migration once it has shipped; add a new one instead.
/// - The last entry's version must equal `SCHEMA_VERSION`.
/// - No destructive changes to vault keys or credential data.
const MIGRATIONS: &[Migration] = &[];

// Compile-time check that migrations are consecutive and end at SCHEMA_VERSION.
const _: () = {
    let mut expected = 2;
    let mut index = 0;

    while index < MIGRATIONS.len() {
        assert!(MIGRATIONS[index].0 == expected);
        expected += 1;
        index += 1;
    }

    assert!(expected - 1 == SCHEMA_VERSION);
};

// Schema version 1: the original tables. `IF NOT EXISTS` lets databases
// created before version markers existed (user_version 0) be stamped as
// version 1 without touching their data.
const SCHEMA_V1: &str = "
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
";

/// Reads the schema version from `PRAGMA user_version`.
pub fn schema_version(connection: &Connection) -> Result<u32, DatabaseError> {
    let raw: i64 = connection.pragma_query_value(None, "user_version", |row| row.get(0))?;

    u32::try_from(raw).map_err(|_| DatabaseError::UnsupportedSchemaVersion(raw))
}

/// Creates or upgrades the schema to `SCHEMA_VERSION`.
///
/// A database from a newer version of the application is refused and left
/// untouched. Each step runs in its own transaction together with its
/// version update, so a failure leaves the database at the previous version.
pub fn initialize_schema(connection: &Connection) -> Result<(), DatabaseError> {
    let version = schema_version(connection)?;

    if version > SCHEMA_VERSION {
        return Err(DatabaseError::UnsupportedSchemaVersion(i64::from(version)));
    }

    if version == 0 {
        // A new database, or one created before version markers existed.
        let transaction = connection.unchecked_transaction()?;
        transaction.execute_batch(SCHEMA_V1)?;
        transaction.pragma_update(None, "user_version", 1)?;
        transaction.commit()?;
    }

    apply_migrations(connection, MIGRATIONS)
}

/// Applies each migration whose version is above the current one.
///
/// Public so tests can verify transactional failure behavior with their
/// own migration lists; the application only uses `MIGRATIONS`.
pub fn apply_migrations(
    connection: &Connection,
    migrations: &[Migration],
) -> Result<(), DatabaseError> {
    for &(target_version, sql) in migrations {
        if schema_version(connection)? >= target_version {
            continue;
        }

        // The migration and its version update commit together, or not at
        // all. Dropping the transaction on error rolls it back.
        let transaction = connection.unchecked_transaction()?;
        transaction.execute_batch(sql)?;
        transaction.pragma_update(None, "user_version", target_version)?;
        transaction.commit()?;
    }

    Ok(())
}
