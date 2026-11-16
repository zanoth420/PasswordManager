use password_manager_lib::backup::{
    decrypt_snapshot, encrypt_snapshot, replace_database_file, rollback_database_file,
};

use password_manager_lib::vault::create_vault;

use rusqlite::Connection;
use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

fn create_valid_snapshot() -> Vec<u8> {
    let mut connection = Connection::open_in_memory().unwrap();

    password_manager_lib::database::initialize_schema(&connection).unwrap();

    create_vault(&mut connection, b"correct password").unwrap();

    connection.serialize(rusqlite::MAIN_DB).unwrap().to_vec()
}

static TEST_DIR_COUNTER: AtomicU64 = AtomicU64::new(0);

fn create_test_directory() -> PathBuf {
    let counter = TEST_DIR_COUNTER.fetch_add(1, Ordering::Relaxed);

    let path = std::env::temp_dir().join(format!(
        "password-manager-restore-test-{}-{}",
        std::process::id(),
        counter
    ));

    fs::create_dir_all(&path).unwrap();

    path
}

#[test]
fn backup_round_trip() {
    let snapshot = create_valid_snapshot();

    let backup = encrypt_snapshot(&snapshot, b"correct password").unwrap();
    let restored = decrypt_snapshot(&backup, b"correct password").unwrap();

    assert_eq!(&restored[..], &snapshot[..]);
}

#[test]
fn backup_password_must_match_vault_master_password() {
    let mut connection = Connection::open_in_memory().unwrap();

    password_manager_lib::database::initialize_schema(&connection).unwrap();

    create_vault(&mut connection, b"original password").unwrap();

    let snapshot = connection.serialize(rusqlite::MAIN_DB).unwrap().to_vec();

    // The backup itself is encrypted successfully, but with a different password.
    let backup = encrypt_snapshot(&snapshot, b"different password").unwrap();

    let result = decrypt_snapshot(&backup, b"different password");

    assert!(matches!(
        result,
        Err(password_manager_lib::backup::BackupError::Authentication)
    ));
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
    let mut connection = Connection::open_in_memory().unwrap();

    connection
        .execute_batch("CREATE TABLE unrelated (id INTEGER PRIMARY KEY);")
        .unwrap();

    let snapshot = connection.serialize(rusqlite::MAIN_DB).unwrap().to_vec();
    let backup = encrypt_snapshot(&snapshot, b"password").unwrap();

    assert!(decrypt_snapshot(&backup, b"password").is_err());
}

#[test]
fn database_replacement_preserves_recovery_copy() {
    let directory = create_test_directory();
    let database_path = directory.join("password_manager.sqlite3");

    let original_database = b"original database contents";
    fs::write(&database_path, original_database).unwrap();

    let snapshot = create_valid_snapshot();

    let recovery_path = replace_database_file(&database_path, &snapshot).unwrap();

    assert_eq!(fs::read(&database_path).unwrap(), snapshot);
    assert_eq!(fs::read(&recovery_path).unwrap(), original_database);

    fs::remove_dir_all(directory).unwrap();
}

#[test]
fn invalid_snapshot_does_not_replace_existing_database() {
    let directory = create_test_directory();
    let database_path = directory.join("password_manager.sqlite3");

    let original_database = b"original database contents";
    fs::write(&database_path, original_database).unwrap();

    let result = replace_database_file(&database_path, b"this is not a valid SQLite database");

    assert!(result.is_err());
    assert_eq!(fs::read(&database_path).unwrap(), original_database);

    fs::remove_dir_all(directory).unwrap();
}

#[test]
fn rollback_restores_previous_database() {
    let directory = create_test_directory();
    let database_path = directory.join("password_manager.sqlite3");

    let original_database = b"original database contents";
    fs::write(&database_path, original_database).unwrap();

    let snapshot = create_valid_snapshot();

    let recovery_path = replace_database_file(&database_path, &snapshot).unwrap();

    rollback_database_file(&database_path, &recovery_path).unwrap();

    assert_eq!(fs::read(&database_path).unwrap(), original_database);

    assert!(!recovery_path.exists());

    fs::remove_dir_all(directory).unwrap();
}
