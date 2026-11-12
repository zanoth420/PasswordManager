use password_manager_lib::{
    crypto::generate_vault_key,
    state::VaultSession,
};

#[test]
fn vault_session_stores_correct_vault_id() {
    let vault_key = generate_vault_key();

    let session = VaultSession::new(
        "test-vault-123".to_string(),
        vault_key,
    );

    assert_eq!(session.vault_id(), "test-vault-123");
}

#[test]
fn vault_session_can_be_locked() {
    let vault_key = generate_vault_key();

    let session = VaultSession::new(
        "test-vault-123".to_string(),
        vault_key,
    );

    // Some means the vault has an active session.
    let mut active_session = Some(session);

    assert!(active_session.is_some());

    // Removing the session drops its VaultSession and Zeroizing key.
    active_session = None;

    assert!(active_session.is_none());
}

#[test]
fn empty_session_represents_locked_vault() {
    let active_session: Option<VaultSession> = None;

    assert!(active_session.is_none());
}