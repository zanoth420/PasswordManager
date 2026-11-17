use password_manager_lib::crypto::{
    ARGON2_64_MIB_T3, ARGON2_256_MIB_T4, Argon2Params, CURRENT_ARGON2_PARAMS,
    SUPPORTED_ARGON2_PARAMS, decrypt_vault_key, derive_wrapping_key, encrypt_vault_key,
    generate_salt, generate_vault_key,
};

// Test 1: Same password + same salt = same wrapping key.
#[test]
fn wrapping_key_derivation_is_consistent() {
    let salt = generate_salt();

    let first = derive_wrapping_key(b"test-password", &salt, &CURRENT_ARGON2_PARAMS).unwrap();
    let second = derive_wrapping_key(b"test-password", &salt, &CURRENT_ARGON2_PARAMS).unwrap();

    assert_eq!(&*first, &*second);
}

// Test 2: Different passwords must produce different keys.
#[test]
fn different_passwords_produce_different_keys() {
    let salt = generate_salt();

    let first = derive_wrapping_key(b"password-one", &salt, &CURRENT_ARGON2_PARAMS).unwrap();
    let second = derive_wrapping_key(b"password-two", &salt, &CURRENT_ARGON2_PARAMS).unwrap();

    assert_ne!(&*first, &*second);
}

// Test 3: A key encrypted with our wrapping key can be recovered.
#[test]
fn vault_key_encryption_round_trip() {
    let vault_key = generate_vault_key();
    let salt = generate_salt();

    let wrapping_key =
        derive_wrapping_key(b"test-password", &salt, &CURRENT_ARGON2_PARAMS).unwrap();

    let (nonce, encrypted_key) =
        encrypt_vault_key(&vault_key, &wrapping_key, "test-vault", "master").unwrap();

    let decrypted_key = decrypt_vault_key(
        &encrypted_key,
        &nonce,
        &wrapping_key,
        "test-vault",
        "master",
    )
    .unwrap();

    assert_eq!(&*vault_key, &*decrypted_key);
}

// Test 4: A wrong password-derived key must fail authentication.
#[test]
fn wrong_wrapping_key_cannot_decrypt_vault_key() {
    let vault_key = generate_vault_key();
    let salt = generate_salt();

    let correct_key =
        derive_wrapping_key(b"correct-password", &salt, &CURRENT_ARGON2_PARAMS).unwrap();

    let wrong_key = derive_wrapping_key(b"wrong-password", &salt, &CURRENT_ARGON2_PARAMS).unwrap();

    let (nonce, encrypted_key) =
        encrypt_vault_key(&vault_key, &correct_key, "test-vault", "master").unwrap();

    let result = decrypt_vault_key(&encrypted_key, &nonce, &wrong_key, "test-vault", "master");

    assert!(result.is_err());
}

// Test 5: Changing the vault ID must invalidate authentication.
#[test]
fn altered_vault_id_prevents_decryption() {
    let vault_key = generate_vault_key();
    let salt = generate_salt();

    let wrapping_key =
        derive_wrapping_key(b"test-password", &salt, &CURRENT_ARGON2_PARAMS).unwrap();

    let (nonce, encrypted_key) =
        encrypt_vault_key(&vault_key, &wrapping_key, "vault-one", "master").unwrap();

    let result = decrypt_vault_key(&encrypted_key, &nonce, &wrapping_key, "vault-two", "master");

    assert!(result.is_err());
}

// New key records use 64 MiB, t=3, p=1, and both settings ever written
// by the application remain supported.
#[test]
fn current_and_previous_argon2_settings_are_supported() {
    assert_eq!(
        CURRENT_ARGON2_PARAMS,
        Argon2Params {
            memory_cost: 64 * 1024,
            iterations: 3,
            parallelism: 1,
        }
    );

    assert!(SUPPORTED_ARGON2_PARAMS.contains(&ARGON2_64_MIB_T3));
    assert!(SUPPORTED_ARGON2_PARAMS.contains(&ARGON2_256_MIB_T4));
}

// Nothing may derive with settings outside the supported list.
#[test]
fn unsupported_argon2_settings_are_rejected() {
    let salt = generate_salt();

    let unsupported = [
        Argon2Params {
            memory_cost: 4 * 1024 * 1024,
            iterations: 3,
            parallelism: 1,
        },
        Argon2Params {
            memory_cost: 8,
            iterations: 1,
            parallelism: 1,
        },
        Argon2Params {
            memory_cost: 64 * 1024,
            iterations: 4,
            parallelism: 1,
        },
        Argon2Params {
            memory_cost: 64 * 1024,
            iterations: 3,
            parallelism: 0,
        },
    ];

    for settings in unsupported {
        assert!(
            derive_wrapping_key(b"test-password", &salt, &settings).is_err(),
            "{settings:?} was accepted"
        );
    }
}

// The stored settings must actually affect the derived key.
#[test]
fn different_argon2_settings_produce_different_keys() {
    let salt = generate_salt();

    let low = derive_wrapping_key(b"test-password", &salt, &ARGON2_64_MIB_T3).unwrap();
    let high = derive_wrapping_key(b"test-password", &salt, &ARGON2_256_MIB_T4).unwrap();

    assert_ne!(&*low, &*high);
}
