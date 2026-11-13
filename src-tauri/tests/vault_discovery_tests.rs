
use rusqlite::{Connection, OptionalExtension};

use password_manager_lib::database::initialize_schema;
use password_manager_lib::vault::create_vault;

#[test]
fn no_vault_returns_none() {
    let connection = Connection::open_in_memory().unwrap();
    initialize_schema(&connection).unwrap();

    let existing_vault: Option<String> = connection
        .query_row(
            "SELECT id FROM vaults ORDER BY created_at ASC LIMIT 1",
            [],
            |row| row.get(0),
        )
        .optional()
        .unwrap();

    assert!(existing_vault.is_none());
}

#[test]
fn created_vault_can_be_discovered() {
    let mut connection = Connection::open_in_memory().unwrap();
    initialize_schema(&connection).unwrap();

    let created = create_vault(
        &mut connection,
        b"test master password",
    )
    .unwrap();

    let existing_vault: Option<String> = connection
        .query_row(
            "SELECT id FROM vaults ORDER BY created_at ASC LIMIT 1",
            [],
            |row| row.get(0),
        )
        .optional()
        .unwrap();

    assert_eq!(existing_vault, Some(created.vault_id));
}
