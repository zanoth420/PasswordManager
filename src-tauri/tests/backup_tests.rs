use password_manager_lib::backup::{create_database_snapshot, decrypt_snapshot, encrypt_snapshot};
use password_manager_lib::vault::create_vault;
use rusqlite::Connection;

fn create_valid_snapshot() -> Vec<u8> {
    let connection = Connection::open_in_memory().unwrap();

    connection
        .execute_batch(
            "
            CREATE TABLE vaults (id TEXT PRIMARY KEY, created_at INTEGER NOT NULL);
            CREATE TABLE vault_keys (id TEXT PRIMARY KEY, vault_id TEXT NOT NULL, key_slot TEXT NOT NULL);
            CREATE TABLE credentials (id TEXT PRIMARY KEY, vault_id TEXT NOT NULL, encrypted_data BLOB NOT NULL);
            ",
        )
        .unwrap();

    connection.serialize(rusqlite::MAIN_DB).unwrap().to_vec()
}

#[test]
fn backup_round_trip() {
    let snapshot = create_valid_snapshot();

    let backup = encrypt_snapshot(&snapshot, b"correct password").unwrap();
    let restored = decrypt_snapshot(&backup, b"correct password").unwrap();

    assert_eq!(&restored[..], &snapshot[..]);
}

#[test]
fn wrong_password_is_rejected() {
    let snapshot = create_valid_snapshot();
    let backup = encrypt_snapshot(&snapshot, b"correct password").unwrap();

    assert!(decrypt_snapshot(&backup, b"wrong password").is_err());
}

#[test]
fn modified_backup_is_rejected() {
    let snapshot = create_valid_snapshot();
    let mut backup = encrypt_snapshot(&snapshot, b"password").unwrap();

    let last = backup.len() - 1;
    backup[last] ^= 1;

    assert!(decrypt_snapshot(&backup, b"password").is_err());
}

#[test]
fn invalid_header_is_rejected() {
    let snapshot = create_valid_snapshot();
    let mut backup = encrypt_snapshot(&snapshot, b"password").unwrap();

    backup[0] ^= 1;

    assert!(decrypt_snapshot(&backup, b"password").is_err());
}

#[test]
fn invalid_sqlite_snapshot_is_rejected() {
    let backup = encrypt_snapshot(b"not a SQLite database", b"password").unwrap();

    assert!(decrypt_snapshot(&backup, b"password").is_err());
}

#[test]
fn database_missing_required_tables_is_rejected() {
    let connection = Connection::open_in_memory().unwrap();

    connection
        .execute_batch("CREATE TABLE unrelated (id INTEGER PRIMARY KEY);")
        .unwrap();

    let snapshot = connection.serialize(rusqlite::MAIN_DB).unwrap().to_vec();
    let backup = encrypt_snapshot(&snapshot, b"password").unwrap();

    assert!(decrypt_snapshot(&backup, b"password").is_err());
}
