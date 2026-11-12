
use password_manager_lib::{
    credentials::{
        decrypt_credential,
        encrypt_credential,
        Credential,
    },
    crypto::generate_vault_key,
};

fn sample_credential() -> Credential {
    Credential {
        title: "GitHub".to_string(),
        website: Some("https://github.com".to_string()),
        username: Some("test@example.com".to_string()),
        password: "SuperSecret123!".to_string(),
        notes: Some("Personal account".to_string()),
    }
}

#[test]
fn credential_encryption_round_trip() {
    let credential = sample_credential();
    let vault_key = generate_vault_key();

    let (nonce, ciphertext) = encrypt_credential(
        &credential,
        &vault_key,
        "vault-123",
        "credential-456",
    )
    .unwrap();

    let decrypted = decrypt_credential(
        &ciphertext,
        &nonce,
        &vault_key,
        "vault-123",
        "credential-456",
    )
    .unwrap();

    assert_eq!(credential, decrypted);
}

#[test]
fn wrong_key_cannot_decrypt_credential() {
    let credential = sample_credential();

    let original_key = generate_vault_key();
    let wrong_key = generate_vault_key();

    let (nonce, ciphertext) = encrypt_credential(
        &credential,
        &original_key,
        "vault-123",
        "credential-456",
    )
    .unwrap();

    let result = decrypt_credential(
        &ciphertext,
        &nonce,
        &wrong_key,
        "vault-123",
        "credential-456",
    );

    assert!(result.is_err());
}

#[test]
fn modified_ciphertext_is_rejected() {
    let credential = sample_credential();
    let vault_key = generate_vault_key();

    let (nonce, mut ciphertext) = encrypt_credential(
        &credential,
        &vault_key,
        "vault-123",
        "credential-456",
    )
    .unwrap();

    // Change one byte to simulate database tampering.
    ciphertext[0] ^= 0x01;

    let result = decrypt_credential(
        &ciphertext,
        &nonce,
        &vault_key,
        "vault-123",
        "credential-456",
    );

    assert!(result.is_err());
}

#[test]
fn modified_credential_id_is_rejected() {
    let credential = sample_credential();
    let vault_key = generate_vault_key();

    let (nonce, ciphertext) = encrypt_credential(
        &credential,
        &vault_key,
        "vault-123",
        "credential-456",
    )
    .unwrap();

    let result = decrypt_credential(
        &ciphertext,
        &nonce,
        &vault_key,
        "vault-123",
        "credential-999",
    );

    assert!(result.is_err());
}

#[test]
fn modified_vault_id_is_rejected() {
    let credential = sample_credential();
    let vault_key = generate_vault_key();

    let (nonce, ciphertext) = encrypt_credential(
        &credential,
        &vault_key,
        "vault-123",
        "credential-456",
    )
    .unwrap();

    let result = decrypt_credential(
        &ciphertext,
        &nonce,
        &vault_key,
        "vault-999",
        "credential-456",
    );

    assert!(result.is_err());
}
