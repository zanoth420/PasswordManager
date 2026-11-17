use password_manager_lib::{
    credentials::{Credential, create_credential, get_credential, list_credentials},
    crypto::{
        ARGON2_256_MIB_T4, CURRENT_ARGON2_PARAMS, derive_wrapping_key, encrypt_vault_key,
        generate_salt,
    },
    database::initialize_schema,
    state::VaultSession,
    vault::{
        MIN_MASTER_PASSWORD_CHARS, VaultError, change_master_password, create_vault, unlock_vault,
        validate_new_master_password,
    },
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

// The stored key record, read back for before/after comparisons.
#[derive(Debug, PartialEq)]
struct KeyRecord {
    id: String,
    key_slot: String,
    salt: Vec<u8>,
    nonce: Vec<u8>,
    wrapped_key: Vec<u8>,
    memory_cost: i64,
    iterations: i64,
    parallelism: i64,
}

fn read_key_record(connection: &Connection, vault_id: &str) -> KeyRecord {
    connection
        .query_row(
            "
            SELECT id, key_slot, salt, nonce, wrapped_key,
                   argon2_memory_cost, argon2_iterations, argon2_parallelism
            FROM vault_keys
            WHERE vault_id = ?1
            ",
            [vault_id],
            |row| {
                Ok(KeyRecord {
                    id: row.get(0)?,
                    key_slot: row.get(1)?,
                    salt: row.get(2)?,
                    nonce: row.get(3)?,
                    wrapped_key: row.get(4)?,
                    memory_cost: row.get(5)?,
                    iterations: row.get(6)?,
                    parallelism: row.get(7)?,
                })
            },
        )
        .unwrap()
}

// Tampered or invalid key metadata must make the change fail without
// writing anything to the key record.
#[test]
fn tampered_key_metadata_blocks_master_password_change() {
    let tampering = [
        "UPDATE vault_keys SET salt = zeroblob(16) WHERE vault_id = ?1",
        "UPDATE vault_keys SET salt = zeroblob(8) WHERE vault_id = ?1",
        "UPDATE vault_keys SET nonce = zeroblob(24) WHERE vault_id = ?1",
        "UPDATE vault_keys SET nonce = zeroblob(12) WHERE vault_id = ?1",
        "UPDATE vault_keys SET key_slot = 'recovery' WHERE vault_id = ?1",
        "UPDATE vault_keys SET argon2_memory_cost = argon2_memory_cost * 2 WHERE vault_id = ?1",
        "UPDATE vault_keys SET argon2_iterations = 1 WHERE vault_id = ?1",
        // Switching to another supported setting must fail authentication,
        // not silently derive a different key.
        "UPDATE vault_keys SET argon2_memory_cost = 262144, argon2_iterations = 4 WHERE vault_id = ?1",
    ];

    for statement in tampering {
        let mut connection = create_test_database();
        let created = create_vault(&mut connection, b"old-password").unwrap();

        connection.execute(statement, [&created.vault_id]).unwrap();
        let tampered_record = read_key_record(&connection, &created.vault_id);

        let result = change_master_password(
            &mut connection,
            &created.vault_id,
            b"old-password",
            b"new-password",
        );

        assert!(
            matches!(result, Err(VaultError::AuthenticationFailed)),
            "change was not rejected after: {statement}"
        );

        // Nothing may have been written over the tampered record.
        assert_eq!(
            read_key_record(&connection, &created.vault_id),
            tampered_record,
            "key record changed after: {statement}"
        );
    }
}

// Argon2 settings outside anything the application would ever write must
// be rejected before key derivation runs, so a modified database cannot
// request an excessively expensive derivation.
#[test]
fn unlock_rejects_modified_argon2_parameters() {
    let tampering = [
        "UPDATE vault_keys SET argon2_memory_cost = 4194304 WHERE vault_id = ?1",
        "UPDATE vault_keys SET argon2_memory_cost = 8 WHERE vault_id = ?1",
        "UPDATE vault_keys SET argon2_iterations = 1 WHERE vault_id = ?1",
        "UPDATE vault_keys SET argon2_iterations = 1000 WHERE vault_id = ?1",
        "UPDATE vault_keys SET argon2_parallelism = 0 WHERE vault_id = ?1",
        "UPDATE vault_keys SET argon2_parallelism = 64 WHERE vault_id = ?1",
    ];

    for statement in tampering {
        let mut connection = create_test_database();
        let created = create_vault(&mut connection, b"correct-password").unwrap();

        connection.execute(statement, [&created.vault_id]).unwrap();

        let result = unlock_vault(&connection, &created.vault_id, b"correct-password");

        assert!(
            matches!(result, Err(VaultError::AuthenticationFailed)),
            "unlock was not rejected after: {statement}"
        );
    }

    // A negative stored value cannot be read as a valid parameter at all.
    let mut connection = create_test_database();
    let created = create_vault(&mut connection, b"correct-password").unwrap();

    connection
        .execute(
            "UPDATE vault_keys SET argon2_memory_cost = -1 WHERE vault_id = ?1",
            [&created.vault_id],
        )
        .unwrap();

    assert!(unlock_vault(&connection, &created.vault_id, b"correct-password").is_err());
}

// A failed database update must leave the original key record in place.
#[test]
fn failed_key_update_leaves_original_password_working() {
    let mut connection = create_test_database();
    let created = create_vault(&mut connection, b"old-password").unwrap();

    let original_record = read_key_record(&connection, &created.vault_id);

    // Simulate a database failure during the key-record update.
    connection
        .execute_batch(
            "
            CREATE TRIGGER fail_key_update BEFORE UPDATE ON vault_keys
            BEGIN
                SELECT RAISE(ABORT, 'simulated update failure');
            END;
            ",
        )
        .unwrap();

    let result = change_master_password(
        &mut connection,
        &created.vault_id,
        b"old-password",
        b"new-password",
    );

    assert!(matches!(result, Err(VaultError::Database(_))));

    connection
        .execute_batch("DROP TRIGGER fail_key_update;")
        .unwrap();

    assert_eq!(
        read_key_record(&connection, &created.vault_id),
        original_record
    );

    // The original password still recovers the same DEK.
    let unlocked = unlock_vault(&connection, &created.vault_id, b"old-password").unwrap();
    assert_eq!(&*created.vault_key, &*unlocked);

    // The attempted new password must not work.
    assert!(unlock_vault(&connection, &created.vault_id, b"new-password").is_err());
}

#[test]
fn credentials_remain_decryptable_after_master_password_change() {
    let mut connection = create_test_database();
    let created = create_vault(&mut connection, b"old-password").unwrap();
    let vault_id = created.vault_id.clone();
    let session = VaultSession::new(vault_id.clone(), created.vault_key);

    let originals: Vec<Credential> = (1..=3)
        .map(|n| Credential {
            title: format!("Test account {n}"),
            website: Some(format!("https://example{n}.test")),
            username: Some(format!("user{n}")),
            password: format!("test-password-{n}"),
            notes: None,
        })
        .collect();

    let ids: Vec<String> = originals
        .iter()
        .map(|credential| create_credential(&connection, &session, credential).unwrap())
        .collect();

    drop(session);

    change_master_password(&mut connection, &vault_id, b"old-password", b"new-password").unwrap();

    // Unlock with the new password, as the application would after a restart.
    let vault_key = unlock_vault(&connection, &vault_id, b"new-password").unwrap();
    let session = VaultSession::new(vault_id, vault_key);

    assert_eq!(
        list_credentials(&connection, &session)
            .unwrap()
            .credentials
            .len(),
        3
    );

    for (id, original) in ids.iter().zip(&originals) {
        let retrieved = get_credential(&connection, &session, id).unwrap();
        assert!(retrieved == *original);
    }
}

// The rewrapped key record uses the current Argon2 settings and fresh
// randomness, while keeping the same record and key slot.
#[test]
fn master_password_change_writes_fresh_key_record() {
    let mut connection = create_test_database();
    let created = create_vault(&mut connection, b"old-password").unwrap();

    let before = read_key_record(&connection, &created.vault_id);

    change_master_password(
        &mut connection,
        &created.vault_id,
        b"old-password",
        b"new-password",
    )
    .unwrap();

    let after = read_key_record(&connection, &created.vault_id);

    assert_eq!(after.id, before.id);
    assert_eq!(after.key_slot, before.key_slot);

    assert_eq!(after.salt.len(), 16);
    assert_eq!(after.nonce.len(), 24);
    assert_ne!(after.salt, before.salt);
    assert_ne!(after.nonce, before.nonce);
    assert_ne!(after.wrapped_key, before.wrapped_key);

    assert_eq!(
        after.memory_cost,
        i64::from(CURRENT_ARGON2_PARAMS.memory_cost)
    );
    assert_eq!(
        after.iterations,
        i64::from(CURRENT_ARGON2_PARAMS.iterations)
    );
    assert_eq!(
        after.parallelism,
        i64::from(CURRENT_ARGON2_PARAMS.parallelism)
    );

    let key_count: i64 = connection
        .query_row("SELECT COUNT(*) FROM vault_keys", [], |row| row.get(0))
        .unwrap();
    assert_eq!(key_count, 1);
}

// A vault whose key record uses older supported settings must unlock with
// its stored settings, and a password change upgrades it to the current ones.
#[test]
fn vault_with_previous_argon2_settings_unlocks_and_upgrades_on_password_change() {
    let mut connection = create_test_database();
    let created = create_vault(&mut connection, b"old-password").unwrap();

    // Rewrap the vault key exactly as the 256 MiB version of the app did.
    let salt = generate_salt();
    let wrapping_key = derive_wrapping_key(b"old-password", &salt, &ARGON2_256_MIB_T4).unwrap();
    let (nonce, wrapped_key) = encrypt_vault_key(
        &created.vault_key,
        &wrapping_key,
        &created.vault_id,
        "master",
    )
    .unwrap();

    connection
        .execute(
            "
            UPDATE vault_keys
            SET salt = ?1, nonce = ?2, wrapped_key = ?3,
                argon2_memory_cost = ?4, argon2_iterations = ?5, argon2_parallelism = ?6
            WHERE vault_id = ?7
            ",
            rusqlite::params![
                salt.as_slice(),
                nonce.as_slice(),
                wrapped_key,
                ARGON2_256_MIB_T4.memory_cost,
                ARGON2_256_MIB_T4.iterations,
                ARGON2_256_MIB_T4.parallelism,
                created.vault_id,
            ],
        )
        .unwrap();

    // Unlock derives with the stored 256 MiB settings.
    let unlocked = unlock_vault(&connection, &created.vault_id, b"old-password").unwrap();
    assert_eq!(&*created.vault_key, &*unlocked);

    change_master_password(
        &mut connection,
        &created.vault_id,
        b"old-password",
        b"new-password",
    )
    .unwrap();

    let record = read_key_record(&connection, &created.vault_id);
    assert_eq!(
        record.memory_cost,
        i64::from(CURRENT_ARGON2_PARAMS.memory_cost)
    );
    assert_eq!(
        record.iterations,
        i64::from(CURRENT_ARGON2_PARAMS.iterations)
    );
    assert_eq!(
        record.parallelism,
        i64::from(CURRENT_ARGON2_PARAMS.parallelism)
    );

    let unlocked = unlock_vault(&connection, &created.vault_id, b"new-password").unwrap();
    assert_eq!(&*created.vault_key, &*unlocked);
}

#[test]
fn new_vault_uses_current_argon2_settings() {
    let mut connection = create_test_database();
    let created = create_vault(&mut connection, b"test-password").unwrap();

    let record = read_key_record(&connection, &created.vault_id);

    assert_eq!(
        record.memory_cost,
        i64::from(CURRENT_ARGON2_PARAMS.memory_cost)
    );
    assert_eq!(
        record.iterations,
        i64::from(CURRENT_ARGON2_PARAMS.iterations)
    );
    assert_eq!(
        record.parallelism,
        i64::from(CURRENT_ARGON2_PARAMS.parallelism)
    );
}

#[test]
fn short_master_password_is_rejected_on_creation() {
    let mut connection = create_test_database();

    // 1, 10 and 11 characters; the minimum is 12.
    for password in ["a", "short pass", "elevenchars"] {
        assert!(
            matches!(
                create_vault(&mut connection, password.as_bytes()),
                Err(VaultError::MasterPasswordTooShort)
            ),
            "{}-character password was accepted",
            password.chars().count()
        );
    }

    let vault_count: i64 = connection
        .query_row("SELECT COUNT(*) FROM vaults", [], |row| row.get(0))
        .unwrap();
    assert_eq!(vault_count, 0);
}

// The minimum counts characters, so multi-byte characters do not count twice.
#[test]
fn minimum_master_password_length_counts_characters_not_bytes() {
    assert_eq!(MIN_MASTER_PASSWORD_CHARS, 12);

    let eleven_accented = "é".repeat(11); // 22 bytes, 11 characters
    let twelve_accented = "é".repeat(12);

    assert!(matches!(
        validate_new_master_password(eleven_accented.as_bytes()),
        Err(VaultError::MasterPasswordTooShort)
    ));
    assert!(validate_new_master_password(twelve_accented.as_bytes()).is_ok());
    assert!(validate_new_master_password(b"twelve-chars").is_ok());
}

#[test]
fn short_new_master_password_is_rejected_and_old_password_still_works() {
    let mut connection = create_test_database();
    let created = create_vault(&mut connection, b"old-password").unwrap();

    let result = change_master_password(
        &mut connection,
        &created.vault_id,
        b"old-password",
        b"too-short",
    );

    assert!(matches!(result, Err(VaultError::MasterPasswordTooShort)));

    let unlocked = unlock_vault(&connection, &created.vault_id, b"old-password").unwrap();
    assert_eq!(&*created.vault_key, &*unlocked);
}

// The length policy applies only to new passwords. A vault whose existing
// password is shorter (created before the policy) must still unlock.
#[test]
fn vault_with_existing_short_password_still_unlocks() {
    let mut connection = create_test_database();
    let created = create_vault(&mut connection, b"temporary-password").unwrap();

    // Rewrap the key with a short password, as an older version allowed.
    let salt = generate_salt();
    let wrapping_key = derive_wrapping_key(b"short", &salt, &CURRENT_ARGON2_PARAMS).unwrap();
    let (nonce, wrapped_key) = encrypt_vault_key(
        &created.vault_key,
        &wrapping_key,
        &created.vault_id,
        "master",
    )
    .unwrap();

    connection
        .execute(
            "UPDATE vault_keys SET salt = ?1, nonce = ?2, wrapped_key = ?3 WHERE vault_id = ?4",
            rusqlite::params![
                salt.as_slice(),
                nonce.as_slice(),
                wrapped_key,
                created.vault_id
            ],
        )
        .unwrap();

    let unlocked = unlock_vault(&connection, &created.vault_id, b"short").unwrap();
    assert_eq!(&*created.vault_key, &*unlocked);
}
