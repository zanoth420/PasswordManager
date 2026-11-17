use password_manager_lib::backup::{
    BackupError, MAX_BACKUP_SIZE, create_database_snapshot, decrypt_snapshot, encrypt_snapshot,
    replace_database_file, rollback_database_file, write_backup_atomically,
};

use password_manager_lib::credentials::{
    Credential, create_credential, get_credential, list_credentials,
};
use password_manager_lib::crypto::{
    ARGON2_256_MIB_T4, CURRENT_ARGON2_PARAMS, derive_wrapping_key, generate_salt,
};

use chacha20poly1305::{
    XChaCha20Poly1305, XNonce,
    aead::{Aead, KeyInit, Payload},
};
use password_manager_lib::database::{SCHEMA_VERSION, initialize_schema, schema_version};
use password_manager_lib::state::VaultSession;
use password_manager_lib::vault::{create_vault, unlock_vault};
use rand::{RngCore, rngs::OsRng};

use rusqlite::Connection;
use std::ffi::OsString;
use std::fs;
use std::os::windows::fs::OpenOptionsExt;
use std::path::{Path, PathBuf};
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

const PASSWORD: &[u8] = b"correct password";

// Serializes an in-memory database and encrypts it as a backup.
fn encrypt_connection(connection: &mut Connection) -> Vec<u8> {
    let snapshot = connection.serialize(rusqlite::MAIN_DB).unwrap().to_vec();
    encrypt_snapshot(&snapshot, PASSWORD).unwrap()
}

// Lists the file names left in a test directory.
fn directory_entries(directory: &Path) -> Vec<OsString> {
    let mut entries: Vec<OsString> = fs::read_dir(directory)
        .unwrap()
        .map(|entry| entry.unwrap().file_name())
        .collect();
    entries.sort();
    entries
}

// Exercises the production snapshot path: a file-backed WAL database with
// committed data still in the WAL, snapshotted through the SQLite Backup
// API, encrypted, decrypted, and reopened.
#[test]
fn file_database_backup_round_trip_preserves_credentials() {
    let directory = create_test_directory();
    let database_path = directory.join("password_manager.sqlite3");

    let mut connection = Connection::open(&database_path).unwrap();
    connection
        .execute_batch(
            "
            PRAGMA foreign_keys = ON;
            PRAGMA journal_mode = WAL;
            PRAGMA synchronous = FULL;
            ",
        )
        .unwrap();
    initialize_schema(&connection).unwrap();

    let created = create_vault(&mut connection, PASSWORD).unwrap();
    let vault_id = created.vault_id.clone();
    let session = VaultSession::new(vault_id.clone(), created.vault_key);

    let originals: Vec<Credential> = (1..=2)
        .map(|n| Credential {
            title: format!("Backup test {n}"),
            website: None,
            username: Some(format!("user{n}")),
            password: format!("test-password-{n}"),
            notes: Some("test notes".to_string()),
        })
        .collect();

    let ids: Vec<String> = originals
        .iter()
        .map(|credential| create_credential(&connection, &session, credential).unwrap())
        .collect();

    // The committed records have not been checkpointed out of the WAL yet.
    let wal_path = directory.join("password_manager.sqlite3-wal");
    assert!(fs::metadata(&wal_path).unwrap().len() > 0);

    let snapshot = create_database_snapshot(&connection).unwrap();

    // The snapshot header is normalized to rollback-journal format.
    assert_eq!(&snapshot[18..20], &[1, 1]);

    let backup = encrypt_snapshot(&snapshot, PASSWORD).unwrap();
    let restored = decrypt_snapshot(&backup, PASSWORD).unwrap();

    let restored_path = directory.join("restored.sqlite3");
    fs::write(&restored_path, &*restored).unwrap();

    let restored_connection = Connection::open(&restored_path).unwrap();

    // The Backup API snapshot carries the schema version marker.
    assert_eq!(
        schema_version(&restored_connection).unwrap(),
        SCHEMA_VERSION
    );

    let vault_key = unlock_vault(&restored_connection, &vault_id, PASSWORD).unwrap();
    let restored_session = VaultSession::new(vault_id, vault_key);

    assert_eq!(
        list_credentials(&restored_connection, &restored_session)
            .unwrap()
            .credentials
            .len(),
        2
    );

    for (id, original) in ids.iter().zip(&originals) {
        let retrieved = get_credential(&restored_connection, &restored_session, id).unwrap();
        assert!(retrieved == *original);
    }

    drop(restored_connection);
    drop(connection);
    fs::remove_dir_all(directory).unwrap();
}

#[test]
fn foreign_key_violation_is_rejected() {
    let mut connection = Connection::open_in_memory().unwrap();
    initialize_schema(&connection).unwrap();
    create_vault(&mut connection, PASSWORD).unwrap();

    // Insert a credential that references a vault which does not exist.
    connection
        .execute_batch(
            "
            PRAGMA foreign_keys = OFF;
            INSERT INTO credentials (id, vault_id, encrypted_data, nonce, created_at, updated_at)
            VALUES ('orphan', 'missing-vault', x'00', x'00', 0, 0);
            ",
        )
        .unwrap();

    let backup = encrypt_connection(&mut connection);

    assert!(matches!(
        decrypt_snapshot(&backup, PASSWORD),
        Err(BackupError::InvalidDatabase)
    ));
}

#[test]
fn table_missing_required_column_is_rejected() {
    let mut connection = Connection::open_in_memory().unwrap();

    // vault_keys is missing argon2_parallelism.
    connection
        .execute_batch(
            "
            CREATE TABLE vaults (id TEXT PRIMARY KEY, created_at INTEGER NOT NULL);
            CREATE TABLE vault_keys (
                id TEXT PRIMARY KEY,
                vault_id TEXT NOT NULL,
                key_slot TEXT NOT NULL,
                salt BLOB NOT NULL,
                nonce BLOB NOT NULL,
                wrapped_key BLOB NOT NULL,
                argon2_memory_cost INTEGER NOT NULL,
                argon2_iterations INTEGER NOT NULL,
                created_at INTEGER NOT NULL
            );
            CREATE TABLE credentials (
                id TEXT PRIMARY KEY,
                vault_id TEXT NOT NULL,
                encrypted_data BLOB NOT NULL,
                nonce BLOB NOT NULL,
                created_at INTEGER NOT NULL,
                updated_at INTEGER NOT NULL
            );
            ",
        )
        .unwrap();

    let backup = encrypt_connection(&mut connection);

    assert!(matches!(
        decrypt_snapshot(&backup, PASSWORD),
        Err(BackupError::InvalidDatabase)
    ));
}

#[test]
fn database_without_a_vault_is_rejected() {
    let mut connection = Connection::open_in_memory().unwrap();
    initialize_schema(&connection).unwrap();

    let backup = encrypt_connection(&mut connection);

    assert!(matches!(
        decrypt_snapshot(&backup, PASSWORD),
        Err(BackupError::InvalidDatabase)
    ));
}

// A valid SQLite header followed by corrupted pages must fail validation.
#[test]
fn corrupted_database_pages_are_rejected() {
    let mut snapshot = create_valid_snapshot();

    let page_size = usize::from(u16::from_be_bytes([snapshot[16], snapshot[17]]));
    assert!(snapshot.len() > page_size);

    // Keep page 1 (header and schema) and overwrite every later page.
    for byte in &mut snapshot[page_size..] {
        *byte = 0xFF;
    }

    let backup = encrypt_snapshot(&snapshot, PASSWORD).unwrap();

    assert!(matches!(
        decrypt_snapshot(&backup, PASSWORD),
        Err(BackupError::SnapshotDeserialization(_) | BackupError::InvalidDatabase)
    ));
}

#[test]
fn unsupported_backup_version_is_rejected() {
    let snapshot = create_valid_snapshot();
    let mut backup = encrypt_snapshot(&snapshot, PASSWORD).unwrap();

    // Bytes 8..10 hold the big-endian format version. Versions 1 and 2
    // are supported; 3 is not.
    backup[8..10].copy_from_slice(&3u16.to_be_bytes());

    assert!(matches!(
        decrypt_snapshot(&backup, PASSWORD),
        Err(BackupError::InvalidFormat)
    ));
}

#[test]
fn truncated_backup_is_rejected() {
    let snapshot = create_valid_snapshot();
    let backup = encrypt_snapshot(&snapshot, PASSWORD).unwrap();

    // The version 2 header is 62 bytes and the authentication tag 16 bytes,
    // so anything shorter than 78 bytes cannot be a valid backup.
    for length in [0, 8, 10, 13, 21, 62, 77] {
        assert!(
            matches!(
                decrypt_snapshot(&backup[..length], PASSWORD),
                Err(BackupError::InvalidFormat)
            ),
            "truncated length {length} was not rejected as invalid format"
        );
    }
}

// Oversized input is rejected by its length alone, before key derivation.
#[test]
fn oversized_backup_is_rejected() {
    let oversized = vec![0u8; MAX_BACKUP_SIZE + 1];

    assert!(matches!(
        decrypt_snapshot(&oversized, PASSWORD),
        Err(BackupError::TooLarge)
    ));
}

// If the current database cannot be moved aside (here, because another
// handle holds it open without sharing), replacement fails, the original
// is untouched, and no temporary files are left behind.
#[test]
fn locked_database_replacement_fails_without_side_effects() {
    let directory = create_test_directory();
    let database_path = directory.join("password_manager.sqlite3");

    let original_database = b"original database contents";
    fs::write(&database_path, original_database).unwrap();

    let snapshot = create_valid_snapshot();

    let lock = fs::OpenOptions::new()
        .read(true)
        .share_mode(0)
        .open(&database_path)
        .unwrap();

    let result = replace_database_file(&database_path, &snapshot);

    drop(lock);

    assert!(matches!(result, Err(BackupError::Io(_))));
    assert_eq!(fs::read(&database_path).unwrap(), original_database);
    assert_eq!(
        directory_entries(&directory),
        vec![OsString::from("password_manager.sqlite3")]
    );

    fs::remove_dir_all(directory).unwrap();
}

#[test]
fn rollback_without_recovery_copy_leaves_database_untouched() {
    let directory = create_test_directory();
    let database_path = directory.join("password_manager.sqlite3");

    let current_database = b"current database contents";
    fs::write(&database_path, current_database).unwrap();

    let missing_recovery = directory.join("missing-recovery.sqlite3");

    assert!(rollback_database_file(&database_path, &missing_recovery).is_err());
    assert_eq!(fs::read(&database_path).unwrap(), current_database);

    fs::remove_dir_all(directory).unwrap();
}

#[test]
fn backup_file_is_written_and_replaced_atomically() {
    let directory = create_test_directory();
    let destination = directory.join("test.pmbackup");

    write_backup_atomically(&destination, b"first backup").unwrap();
    assert_eq!(fs::read(&destination).unwrap(), b"first backup");

    write_backup_atomically(&destination, b"second, longer backup").unwrap();
    assert_eq!(fs::read(&destination).unwrap(), b"second, longer backup");

    // No temporary files remain beside the destination.
    assert_eq!(
        directory_entries(&directory),
        vec![OsString::from("test.pmbackup")]
    );

    fs::remove_dir_all(directory).unwrap();
}

// Builds a version 1 backup exactly as the application wrote them before
// format version 2: MAGIC | version 1 | salt | nonce, header as AAD, with
// the 256 MiB settings that every v1 backup since commit c63d5cb used.
fn encrypt_v1_backup(snapshot: &[u8], password: &[u8]) -> Vec<u8> {
    let salt = generate_salt();
    let mut nonce = [0u8; 24];
    OsRng.fill_bytes(&mut nonce);

    let key = derive_wrapping_key(password, &salt, &ARGON2_256_MIB_T4).unwrap();
    let cipher = XChaCha20Poly1305::new_from_slice(&*key).unwrap();

    let mut header = Vec::new();
    header.extend_from_slice(b"PMBACKUP");
    header.extend_from_slice(&1u16.to_be_bytes());
    header.extend_from_slice(&salt);
    header.extend_from_slice(&nonce);

    let ciphertext = cipher
        .encrypt(
            XNonce::from_slice(&nonce),
            Payload {
                msg: snapshot,
                aad: &header,
            },
        )
        .unwrap();

    [header, ciphertext].concat()
}

#[test]
fn version_1_backup_is_still_readable() {
    let snapshot = create_valid_snapshot();
    let backup = encrypt_v1_backup(&snapshot, PASSWORD);

    let restored = decrypt_snapshot(&backup, PASSWORD).unwrap();
    assert_eq!(&restored[..], &snapshot[..]);

    assert!(matches!(
        decrypt_snapshot(&backup, b"wrong password"),
        Err(BackupError::Authentication)
    ));
}

#[test]
fn new_backups_use_version_2_with_current_settings() {
    let snapshot = create_valid_snapshot();
    let backup = encrypt_snapshot(&snapshot, PASSWORD).unwrap();

    assert_eq!(&backup[..8], b"PMBACKUP");
    assert_eq!(&backup[8..10], &2u16.to_be_bytes());
    assert_eq!(
        &backup[10..14],
        &CURRENT_ARGON2_PARAMS.memory_cost.to_be_bytes()
    );
    assert_eq!(
        &backup[14..18],
        &CURRENT_ARGON2_PARAMS.iterations.to_be_bytes()
    );
    assert_eq!(
        &backup[18..22],
        &CURRENT_ARGON2_PARAMS.parallelism.to_be_bytes()
    );
}

// Unsupported settings in a version 2 header are rejected as an invalid
// format before any key derivation is attempted.
#[test]
fn unsupported_settings_in_backup_header_are_rejected() {
    let snapshot = create_valid_snapshot();
    let original = encrypt_snapshot(&snapshot, PASSWORD).unwrap();

    let tampering: [(usize, u32); 4] = [
        (10, 4 * 1024 * 1024), // 4 GiB of memory
        (10, 8),
        (14, 1_000), // iterations
        (18, 0),     // parallelism
    ];

    for (offset, value) in tampering {
        let mut backup = original.clone();
        backup[offset..offset + 4].copy_from_slice(&value.to_be_bytes());

        assert!(
            matches!(
                decrypt_snapshot(&backup, PASSWORD),
                Err(BackupError::InvalidFormat)
            ),
            "value {value} at offset {offset} was not rejected"
        );
    }
}

// Changing the header to another supported setting must fail
// authentication, because the header is authenticated as AAD.
#[test]
fn switched_settings_in_backup_header_fail_authentication() {
    let snapshot = create_valid_snapshot();
    let mut backup = encrypt_snapshot(&snapshot, PASSWORD).unwrap();

    backup[10..14].copy_from_slice(&ARGON2_256_MIB_T4.memory_cost.to_be_bytes());
    backup[14..18].copy_from_slice(&ARGON2_256_MIB_T4.iterations.to_be_bytes());

    assert!(matches!(
        decrypt_snapshot(&backup, PASSWORD),
        Err(BackupError::Authentication)
    ));
}

// Builds a snapshot of a valid vault database with the given schema version.
fn snapshot_with_schema_version(version: i64) -> Vec<u8> {
    let mut connection = Connection::open_in_memory().unwrap();
    initialize_schema(&connection).unwrap();
    create_vault(&mut connection, PASSWORD).unwrap();

    connection
        .pragma_update(None, "user_version", version)
        .unwrap();

    connection.serialize(rusqlite::MAIN_DB).unwrap().to_vec()
}

// A backup from a newer schema is rejected on decryption and can never be
// installed over the current database.
#[test]
fn backup_from_newer_schema_is_rejected() {
    let snapshot = snapshot_with_schema_version(i64::from(SCHEMA_VERSION) + 1);
    let backup = encrypt_snapshot(&snapshot, PASSWORD).unwrap();

    assert!(matches!(
        decrypt_snapshot(&backup, PASSWORD),
        Err(BackupError::UnsupportedSchemaVersion)
    ));

    let directory = create_test_directory();
    let database_path = directory.join("password_manager.sqlite3");
    let original_database = b"original database contents";
    fs::write(&database_path, original_database).unwrap();

    assert!(matches!(
        replace_database_file(&database_path, &snapshot),
        Err(BackupError::UnsupportedSchemaVersion)
    ));
    assert_eq!(fs::read(&database_path).unwrap(), original_database);

    fs::remove_dir_all(directory).unwrap();
}

// Every backup made before version markers existed has user_version 0.
// It must still restore, and is stamped as the current version once
// installed and opened, as the restore command does.
#[test]
fn unversioned_backup_restores_and_is_stamped() {
    let snapshot = snapshot_with_schema_version(0);
    let backup = encrypt_snapshot(&snapshot, PASSWORD).unwrap();

    let restored = decrypt_snapshot(&backup, PASSWORD).unwrap();

    let directory = create_test_directory();
    let database_path = directory.join("password_manager.sqlite3");
    fs::write(&database_path, b"original database contents").unwrap();

    replace_database_file(&database_path, &restored).unwrap();

    let connection = Connection::open(&database_path).unwrap();
    assert_eq!(schema_version(&connection).unwrap(), 0);

    initialize_schema(&connection).unwrap();
    assert_eq!(schema_version(&connection).unwrap(), SCHEMA_VERSION);

    let vault_id: String = connection
        .query_row("SELECT id FROM vaults", [], |row| row.get(0))
        .unwrap();
    assert!(unlock_vault(&connection, &vault_id, PASSWORD).is_ok());

    drop(connection);
    fs::remove_dir_all(directory).unwrap();
}

#[test]
fn backup_write_to_missing_directory_fails_cleanly() {
    let directory = create_test_directory();
    let destination = directory.join("missing").join("test.pmbackup");

    assert!(write_backup_atomically(&destination, b"backup").is_err());
    assert!(directory_entries(&directory).is_empty());

    fs::remove_dir_all(directory).unwrap();
}
