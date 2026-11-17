use serde::{Deserialize, Serialize};

pub const MAX_TITLE_BYTES: usize = 256;
pub const MAX_WEBSITE_BYTES: usize = 2_048;
pub const MAX_USERNAME_BYTES: usize = 1_024;
pub const MAX_PASSWORD_BYTES: usize = 4_096;
pub const MAX_NOTES_BYTES: usize = 16_384;
pub const MAX_SERIALIZED_CREDENTIAL_BYTES: usize = 32 * 1024;

#[derive(Serialize, Deserialize, PartialEq, Eq)]
pub struct Credential {
    pub title: String,
    pub website: Option<String>,
    pub username: Option<String>,
    pub password: String,
    pub notes: Option<String>,
}

impl Credential {
    pub fn validate(&self) -> Result<(), &'static str> {
        if self.title.trim().is_empty() {
            return Err("Title cannot be empty");
        }

        if self.title.len() > MAX_TITLE_BYTES {
            return Err("Title is too long");
        }

        if self
            .website
            .as_ref()
            .is_some_and(|v| v.len() > MAX_WEBSITE_BYTES)
        {
            return Err("Website is too long");
        }

        if self
            .username
            .as_ref()
            .is_some_and(|v| v.len() > MAX_USERNAME_BYTES)
        {
            return Err("Username is too long");
        }

        if self.password.is_empty() {
            return Err("Password cannot be empty");
        }

        if self.password.len() > MAX_PASSWORD_BYTES {
            return Err("Password is too long");
        }

        if self
            .notes
            .as_ref()
            .is_some_and(|v| v.len() > MAX_NOTES_BYTES)
        {
            return Err("Notes are too long");
        }

        Ok(())
    }
}

#[derive(Serialize, Deserialize, PartialEq, Eq)]
pub struct CredentialSummary {
    pub id: String,
    pub title: String,
    pub website: Option<String>,
    pub username: Option<String>,
}

/// The readable credentials in a vault, plus how many records could not
/// be authenticated or decoded. No data from unreadable records is returned.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CredentialList {
    pub credentials: Vec<CredentialSummary>,
    pub unreadable_count: usize,
}
