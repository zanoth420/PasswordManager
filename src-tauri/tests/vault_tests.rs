use password_manager_lib::{
    database::initialize_schema,
    vault::{change_master_password, create_vault, unlock_vault},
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

    let created = create_vault(&mut connection, b"test-master-password").unwrap();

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

    let created = create_vault(&mut connection, b"test-master-password").unwrap();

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
        .query_row("SELECT COUNT(*) FROM vaults", [], |row| row.get(0))
        .unwrap();

    assert_eq!(vault_count, 0);
}

#[test]
fn vault_unlocks_with_correct_password() {
    let mut connection = create_test_database();

    let created = create_vault(&mut connection, b"correct-password").unwrap();

    let unlocked = unlock_vault(&connection, &created.vault_id, b"correct-password").unwrap();

    // Unlocking must recover the exact same DEK.
    assert_eq!(&*created.vault_key, &*unlocked);
}

#[test]
fn vault_rejects_wrong_password() {
    let mut connection = create_test_database();

    let created = create_vault(&mut connection, b"correct-password").unwrap();

    let result = unlock_vault(&connection, &created.vault_id, b"wrong-password");

    assert!(matches!(
        result,
        Err(password_manager_lib::vault::VaultError::AuthenticationFailed)
    ));
}

#[test]
fn vault_rejects_unknown_vault_id() {
    let connection = create_test_database();

    let result = unlock_vault(&connection, "nonexistent-vault", b"some-password");

    assert!(matches!(
        result,
        Err(password_manager_lib::vault::VaultError::AuthenticationFailed)
    ));
}

#[test]
fn vault_rejects_tampered_wrapped_key() {
    let mut connection = create_test_database();

    let created = create_vault(&mut connection, b"correct-password").unwrap();

    // Simulate someone modifying the encrypted key in the database.
    connection
        .execute(
            "UPDATE vault_keys SET wrapped_key = zeroblob(48) WHERE vault_id = ?1",
            [&created.vault_id],
        )
        .unwrap();

    let result = unlock_vault(&connection, &created.vault_id, b"correct-password");

    assert!(matches!(
        result,
        Err(password_manager_lib::vault::VaultError::AuthenticationFailed)
    ));
}

#[test]
fn master_password_change_preserves_vault_key() {
    let mut connection = create_test_database();

    let created = create_vault(&mut connection, b"old-password").unwrap();

    change_master_password(
        &mut connection,
        &created.vault_id,
        b"old-password",
        b"new-password",
    )
    .unwrap();

    // The old password must no longer work.
    let old_result = unlock_vault(&connection, &created.vault_id, b"old-password");
    assert!(old_result.is_err());

    // The new password must unlock the vault.
    let unlocked = unlock_vault(&connection, &created.vault_id, b"new-password").unwrap();

    // The original DEK must remain exactly the same.
    assert_eq!(&*created.vault_key, &*unlocked);
}

#[test]
fn wrong_current_password_does_not_change_master_password() {
    let mut connection = create_test_database();

    let created = create_vault(&mut connection, b"old-password").unwrap();

    let result = change_master_password(
        &mut connection,
        &created.vault_id,
        b"wrong-password",
        b"new-password",
    );

    assert!(result.is_err());

    // The original password must still work.
    let unlocked = unlock_vault(&connection, &created.vault_id, b"old-password").unwrap();

    assert_eq!(&*created.vault_key, &*unlocked);

    // The attempted new password must not work.
    assert!(unlock_vault(&connection, &created.vault_id, b"new-password").is_err());
}

#[test]
fn empty_new_master_password_is_rejected() {
    let mut connection = create_test_database();

    let created = create_vault(&mut connection, b"old-password").unwrap();

    let result = change_master_password(&mut connection, &created.vault_id, b"old-password", b"");

    assert!(result.is_err());

    // The original password must remain valid.
    assert!(unlock_vault(&connection, &created.vault_id, b"old-password").is_ok());
}
