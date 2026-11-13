use rusqlite::{Connection, params};

use password_manager_lib::credentials::{
    Credential, create_credential, delete_credential, get_credential, list_credentials,
    update_credential,
};
use password_manager_lib::database::initialize_schema;
use password_manager_lib::state::VaultSession;
use password_manager_lib::vault::{create_vault, unlock_vault};

const MASTER_PASSWORD: &[u8] = b"test master password";

fn setup_vault(connection: &mut Connection) -> VaultSession {
    initialize_schema(connection).unwrap();

    // Create a vault, then unlock it as the application normally would.
    let created = create_vault(connection, MASTER_PASSWORD).unwrap();
    let vault_id = created.vault_id;

    let vault_key = unlock_vault(connection, &vault_id, MASTER_PASSWORD).unwrap();

    VaultSession::new(vault_id, vault_key)
}

fn sample_credential() -> Credential {
    Credential {
        title: "GitHub".to_string(),
        website: Some("https://github.com".to_string()),
        username: Some("test_user".to_string()),
        password: "SuperSecretPassword123!".to_string(),
        notes: Some("Test account notes".to_string()),
    }
}

#[test]
fn credential_crud_round_trip() {
    let mut connection = Connection::open_in_memory().unwrap();
    let session = setup_vault(&mut connection);

    let original = sample_credential();

    // CREATE
    let id = create_credential(&connection, &session, &original).unwrap();

    // LIST
    let summaries = list_credentials(&connection, &session).unwrap();
    assert_eq!(summaries.len(), 1);
    assert_eq!(summaries[0].id, id);
    assert_eq!(summaries[0].title, "GitHub");

    // GET
    let retrieved = get_credential(&connection, &session, &id).unwrap();
    assert_eq!(retrieved, original);

    // UPDATE
    let updated = Credential {
        title: "GitHub Personal".to_string(),
        website: Some("https://github.com".to_string()),
        username: Some("new_user".to_string()),
        password: "AnotherSecretPassword456!".to_string(),
        notes: Some("Updated notes".to_string()),
    };

    update_credential(&connection, &session, &id, &updated).unwrap();

    let retrieved = get_credential(&connection, &session, &id).unwrap();
    assert_eq!(retrieved, updated);

    // DELETE
    delete_credential(&connection, &session, &id).unwrap();

    assert!(get_credential(&connection, &session, &id).is_err());
    assert!(list_credentials(&connection, &session).unwrap().is_empty());
}

#[test]
fn credentials_are_isolated_between_vaults() {
    let mut connection = Connection::open_in_memory().unwrap();

    let session_one = setup_vault(&mut connection);
    let session_two = setup_vault(&mut connection);

    let credential_id = create_credential(&connection, &session_one, &sample_credential()).unwrap();

    // The second vault must not be able to access the first vault's record.
    assert!(get_credential(&connection, &session_two, &credential_id).is_err());

    assert!(
        list_credentials(&connection, &session_two)
            .unwrap()
            .is_empty()
    );

    assert!(delete_credential(&connection, &session_two, &credential_id).is_err());

    // The original vault must still have its credential.
    assert_eq!(
        list_credentials(&connection, &session_one).unwrap().len(),
        1
    );
}

#[test]
fn credential_data_is_encrypted_and_tampering_is_detected() {
    let mut connection = Connection::open_in_memory().unwrap();
    let session = setup_vault(&mut connection);

    let credential = sample_credential();
    let id = create_credential(&connection, &session, &credential).unwrap();

    // Read the raw encrypted bytes directly from SQLite.
    let encrypted_data: Vec<u8> = connection
        .query_row(
            "SELECT encrypted_data FROM credentials WHERE id = ?1",
            params![id],
            |row| row.get(0),
        )
        .unwrap();

    // The recognizable password must not appear in the stored ciphertext.
    assert!(
        !encrypted_data
            .windows(credential.password.len())
            .any(|window| window == credential.password.as_bytes())
    );

    // Change one byte in the ciphertext.
    connection
        .execute(
            "UPDATE credentials SET encrypted_data = ?1 WHERE id = ?2",
            params![
                {
                    let mut altered = encrypted_data.clone();
                    altered[0] ^= 0xFF;
                    altered
                },
                id
            ],
        )
        .unwrap();

    // Authenticated encryption must reject modified ciphertext.
    assert!(get_credential(&connection, &session, &id).is_err());
}
