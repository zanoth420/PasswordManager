
use password_manager_lib::{
    database::initialize_schema,
    vault::create_vault,
};
use rusqlite::Connection;

// Creates a fresh temporary database for each test.
fn create_test_database() -> Connection {
    let connection = Connection::open_in_memory().unwrap();

    initialize_schema(&connection).unwrap();

    connection
}

// Test 1: Creating a vault should save its records in SQLite.
#[test]
fn vault_creation_persists_records() {
    let mut connection = create_test_database();

    let created = create_vault(
        &mut connection,
        b"test-master-password",
    )
    .unwrap();

    let vault_count: i64 = connection
        .query_row(
            "SELECT COUNT(*) FROM vaults WHERE id = ?1",
            [&created.vault_id],
            |row| row.get(0),
        )
        .unwrap();

    let key_count: i64 = connection
        .query_row(
            "SELECT COUNT(*) FROM vault_keys WHERE vault_id = ?1",
            [&created.vault_id],
            |row| row.get(0),
        )
        .unwrap();

    assert_eq!(vault_count, 1);
    assert_eq!(key_count, 1);
}

// Test 2: The vault key should never be stored directly in SQLite.
#[test]
fn vault_key_is_stored_wrapped() {
    let mut connection = create_test_database();

    let created = create_vault(
        &mut connection,
        b"test-master-password",
    )
    .unwrap();

    let stored_key: Vec<u8> = connection
        .query_row(
            "SELECT wrapped_key FROM vault_keys WHERE vault_id = ?1",
            [&created.vault_id],
            |row| row.get(0),
        )
        .unwrap();

    // XChaCha20-Poly1305 adds a 16-byte authentication tag.
    assert_eq!(stored_key.len(), 32 + 16);

    // The stored ciphertext must not equal the raw vault key.
    assert_ne!(stored_key.as_slice(), &created.vault_key[..]);
}

// Test 3: An empty master password must be rejected.
#[test]
fn empty_master_password_is_rejected() {
    let mut connection = create_test_database();

    let result = create_vault(&mut connection, b"");

    assert!(result.is_err());

    let vault_count: i64 = connection
        .query_row(
            "SELECT COUNT(*) FROM vaults",
            [],
            |row| row.get(0),
        )
        .unwrap();

    assert_eq!(vault_count, 0);
}
