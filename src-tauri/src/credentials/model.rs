
use serde::{Deserialize, Serialize};

/// Contains the sensitive information belonging to one credential.
///
/// This structure is serialized and encrypted before database storage.
/// None of these fields should be stored as plaintext in SQLite.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Credential {
    pub title: String,
    pub website: Option<String>,
    pub username: Option<String>,
    pub password: String,
    pub notes: Option<String>,
}

/// Safe, lightweight information for displaying credentials in a list.
/// Passwords and notes are deliberately excluded.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct CredentialSummary {
    pub id: String,
    pub title: String,
    pub website: Option<String>,
    pub username: Option<String>,
}