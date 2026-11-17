use password_manager_lib::{
    credentials::{Credential, decrypt_credential, encrypt_credential},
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

    let (nonce, ciphertext) =
        encrypt_credential(&credential, &vault_key, "vault-123", "credential-456").unwrap();

    let decrypted = decrypt_credential(
        &ciphertext,
        &nonce,
        &vault_key,
        "vault-123",
        "credential-456",
    )
    .unwrap();

    assert!(credential == decrypted);
}

#[test]
fn wrong_key_cannot_decrypt_credential() {
    let credential = sample_credential();

    let original_key = generate_vault_key();
    let wrong_key = generate_vault_key();

    let (nonce, ciphertext) =
        encrypt_credential(&credential, &original_key, "vault-123", "credential-456").unwrap();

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

    let (nonce, mut ciphertext) =
        encrypt_credential(&credential, &vault_key, "vault-123", "credential-456").unwrap();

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

    let (nonce, ciphertext) =
        encrypt_credential(&credential, &vault_key, "vault-123", "credential-456").unwrap();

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

    let (nonce, ciphertext) =
        encrypt_credential(&credential, &vault_key, "vault-123", "credential-456").unwrap();

    let result = decrypt_credential(
        &ciphertext,
        &nonce,
        &vault_key,
        "vault-999",
        "credential-456",
    );

    assert!(result.is_err());
}

#[test]
fn empty_title_is_rejected() {
    let mut credential = sample_credential();
    credential.title = "   ".to_string();

    let vault_key = generate_vault_key();

    let result = encrypt_credential(&credential, &vault_key, "vault-123", "credential-456");

    assert!(result.is_err());
}

#[test]
fn empty_password_is_rejected() {
    let mut credential = sample_credential();
    credential.password.clear();

    let vault_key = generate_vault_key();

    let result = encrypt_credential(&credential, &vault_key, "vault-123", "credential-456");

    assert!(result.is_err());
}

#[test]
fn oversized_title_is_rejected() {
    let mut credential = sample_credential();
    credential.title = "A".repeat(257);

    let vault_key = generate_vault_key();

    let result = encrypt_credential(&credential, &vault_key, "vault-123", "credential-456");

    assert!(result.is_err());
}

#[test]
fn oversized_password_is_rejected() {
    let mut credential = sample_credential();
    credential.password = "A".repeat(4097);

    let vault_key = generate_vault_key();

    let result = encrypt_credential(&credential, &vault_key, "vault-123", "credential-456");

    assert!(result.is_err());
}

#[test]
fn oversized_serialized_credential_is_rejected() {
    let mut credential = sample_credential();

    // Control characters expand when JSON-serialized.
    credential.notes = Some("\n".repeat(16_384));

    let vault_key = generate_vault_key();

    let result = encrypt_credential(&credential, &vault_key, "vault-123", "credential-456");

    assert!(result.is_err());
}

#[test]
fn oversized_ciphertext_is_rejected() {
    let vault_key = generate_vault_key();
    let nonce = [0u8; 24];
    let ciphertext = vec![0u8; 32 * 1024 + 17];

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
fn modified_nonce_is_rejected() {
    let credential = sample_credential();
    let vault_key = generate_vault_key();

    let (mut nonce, ciphertext) =
        encrypt_credential(&credential, &vault_key, "vault-123", "credential-456").unwrap();

    nonce[0] ^= 0x01;

    let result = decrypt_credential(
        &ciphertext,
        &nonce,
        &vault_key,
        "vault-123",
        "credential-456",
    );

    assert!(result.is_err());
}

// Truncated ciphertext, including empty input and a bare authentication
// tag, must be rejected cleanly rather than panicking.
#[test]
fn truncated_ciphertext_is_rejected() {
    let credential = sample_credential();
    let vault_key = generate_vault_key();

    let (nonce, ciphertext) =
        encrypt_credential(&credential, &vault_key, "vault-123", "credential-456").unwrap();

    for length in [0, 1, 15, 16, ciphertext.len() - 1] {
        let result = decrypt_credential(
            &ciphertext[..length],
            &nonce,
            &vault_key,
            "vault-123",
            "credential-456",
        );

        assert!(result.is_err(), "truncated length {length} was accepted");
    }
}
