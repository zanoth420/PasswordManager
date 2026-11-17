// Must match MIN_MASTER_PASSWORD_CHARS in src-tauri/src/vault/creation.rs.
// The Rust check is authoritative; this only gives earlier feedback.
export const MIN_MASTER_PASSWORD_LENGTH = 12;

// Counts characters (code points) the same way the Rust check does.
export function isMasterPasswordLongEnough(password: string) {
  return [...password].length >= MIN_MASTER_PASSWORD_LENGTH;
}

export const masterPasswordTooShortMessage = `The master password must be at least ${MIN_MASTER_PASSWORD_LENGTH} characters.`;
