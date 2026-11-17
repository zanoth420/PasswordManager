use password_manager_lib::database::{
    DatabaseError, SCHEMA_VERSION, apply_migrations, initialize_schema, schema_version,
};
use password_manager_lib::vault::{create_vault, unlock_vault};

use rusqlite::Connection;

fn table_names(connection: &Connection) -> Vec<String> {
    let mut statement = connection
        .prepare("SELECT name FROM sqlite_master WHERE type = 'table' ORDER BY name")
        .unwrap();

    statement
        .query_map([], |row| row.get(0))
        .unwrap()
        .collect::<Result<_, _>>()
        .unwrap()
}

fn set_version(connection: &Connection, version: i64) {
    connection
        .pragma_update(None, "user_version", version)
        .unwrap();
}

fn initialized_database() -> Connection {
    let connection = Connection::open_in_memory().unwrap();
    initialize_schema(&connection).unwrap();
    connection
}

#[test]
fn new_database_is_created_at_current_version() {
    let connection = initialized_database();

    assert_eq!(SCHEMA_VERSION, 1);
    assert_eq!(schema_version(&connection).unwrap(), SCHEMA_VERSION);
    assert_eq!(
        table_names(&connection),
        vec!["credentials", "vault_keys", "vaults"]
    );
}

#[test]
fn initialization_is_idempotent() {
    let connection = initialized_database();

    initialize_schema(&connection).unwrap();
    initialize_schema(&connection).unwrap();

    assert_eq!(schema_version(&connection).unwrap(), SCHEMA_VERSION);
}

// Databases created before version markers existed have user_version 0.
// They must be stamped as version 1 without any change to their data.
#[test]
fn unversioned_database_is_stamped_without_changing_data() {
    let mut connection = initialized_database();
    let created = create_vault(&mut connection, b"test-password").unwrap();

    set_version(&connection, 0);

    initialize_schema(&connection).unwrap();

    assert_eq!(schema_version(&connection).unwrap(), 1);

    let unlocked = unlock_vault(&connection, &created.vault_id, b"test-password").unwrap();
    assert_eq!(&*created.vault_key, &*unlocked);
}

// A database from a newer version of the application is refused and its
// version marker is left as it was.
#[test]
fn newer_schema_is_refused_and_left_untouched() {
    for newer in [2i64, 100] {
        let connection = initialized_database();
        set_version(&connection, newer);

        let result = initialize_schema(&connection);

        assert!(
            matches!(result, Err(DatabaseError::UnsupportedSchemaVersion(found)) if found == newer),
            "version {newer} was not refused"
        );
        assert_eq!(i64::from(schema_version(&connection).unwrap()), newer);
    }
}

#[test]
fn negative_schema_version_is_refused() {
    let connection = initialized_database();
    set_version(&connection, -1);

    assert!(matches!(
        initialize_schema(&connection),
        Err(DatabaseError::UnsupportedSchemaVersion(-1))
    ));
}

#[test]
fn migrations_apply_in_order_and_only_once() {
    let connection = initialized_database();

    let migrations = [
        (2, "CREATE TABLE migration_test (id INTEGER PRIMARY KEY);"),
        (3, "ALTER TABLE migration_test ADD COLUMN name TEXT;"),
    ];

    apply_migrations(&connection, &migrations).unwrap();
    assert_eq!(schema_version(&connection).unwrap(), 3);

    // Running again skips migrations that have already been applied.
    apply_migrations(&connection, &migrations).unwrap();
    assert_eq!(schema_version(&connection).unwrap(), 3);

    connection
        .execute("INSERT INTO migration_test (id, name) VALUES (1, 'ok')", [])
        .unwrap();
}

// A migration that fails partway through must leave no trace: neither its
// earlier statements nor a version change.
#[test]
fn failed_migration_rolls_back_completely() {
    let connection = initialized_database();
    let tables_before = table_names(&connection);

    let migrations = [(
        2,
        "
        CREATE TABLE partial_migration (id INTEGER);
        INSERT INTO table_that_does_not_exist VALUES (1);
        ",
    )];

    assert!(apply_migrations(&connection, &migrations).is_err());

    assert_eq!(schema_version(&connection).unwrap(), 1);
    assert_eq!(table_names(&connection), tables_before);
}

// A failing migration stops the sequence; earlier successful migrations
// stay committed and later ones are not run.
#[test]
fn failed_migration_stops_later_migrations() {
    let connection = initialized_database();

    let migrations = [
        (2, "CREATE TABLE step_two (id INTEGER);"),
        (3, "INSERT INTO table_that_does_not_exist VALUES (1);"),
        (4, "CREATE TABLE step_four (id INTEGER);"),
    ];

    assert!(apply_migrations(&connection, &migrations).is_err());

    assert_eq!(schema_version(&connection).unwrap(), 2);

    let tables = table_names(&connection);
    assert!(tables.contains(&"step_two".to_string()));
    assert!(!tables.contains(&"step_four".to_string()));
}
