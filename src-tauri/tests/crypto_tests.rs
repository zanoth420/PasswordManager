
use password_manager_lib::crypto::{
    decrypt_vault_key,
    derive_wrapping_key,
    encrypt_vault_key,
    generate_salt,
    generate_vault_key,
};

// Test 1: Same password + same salt = same wrapping key.
#[test]
fn wrapping_key_derivation_is_consistent() {
    let salt = generate_salt();

    let first = derive_wrapping_key(b"test-password", &salt).unwrap();
    let second = derive_wrapping_key(b"test-password", &salt).unwrap();

    assert_eq!(&*first, &*second);
}

// Test 2: Different passwords must produce different keys.
#[test]
fn different_passwords_produce_different_keys() {
    let salt = generate_salt();

    let first = derive_wrapping_key(b"password-one", &salt).unwrap();
    let second = derive_wrapping_key(b"password-two", &salt).unwrap();

    assert_ne!(&*first, &*second);
}

// Test 3: A key encrypted with our wrapping key can be recovered.
#[test]
fn vault_key_encryption_round_trip() {
    let vault_key = generate_vault_key();
    let salt = generate_salt();

    let wrapping_key =
        derive_wrapping_key(b"test-password", &salt).unwrap();

    let (nonce, encrypted_key) =
        encrypt_vault_key(
            &vault_key,
            &wrapping_key,
            "test-vault",
            "master",
        )
        .unwrap();

    let decrypted_key =
        decrypt_vault_key(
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
        derive_wrapping_key(b"correct-password", &salt).unwrap();

    let wrong_key =
        derive_wrapping_key(b"wrong-password", &salt).unwrap();

    let (nonce, encrypted_key) =
        encrypt_vault_key(
            &vault_key,
            &correct_key,
            "test-vault",
            "master",
        )
        .unwrap();

    let result = decrypt_vault_key(
        &encrypted_key,
        &nonce,
        &wrong_key,
        "test-vault",
        "master",
    );

    assert!(result.is_err());
}

// Test 5: Changing the vault ID must invalidate authentication.
#[test]
fn altered_vault_id_prevents_decryption() {
    let vault_key = generate_vault_key();
    let salt = generate_salt();

    let wrapping_key =
        derive_wrapping_key(b"test-password", &salt).unwrap();

    let (nonce, encrypted_key) =
        encrypt_vault_key(
            &vault_key,
            &wrapping_key,
            "vault-one",
            "master",
        )
        .unwrap();

    let result = decrypt_vault_key(
        &encrypted_key,
        &nonce,
        &wrapping_key,
        "vault-two",
        "master",
    );

    assert!(result.is_err());
}
