# Personal Password Manager --- Development Plan

**Platform:** Windows desktop\
**IDE:** Visual Studio Code\
**Framework:** Tauri 2\
**Frontend:** React + TypeScript\
**Backend:** Rust\
**Storage:** SQLite\
**Initial operating model:** Local-first and offline; one vault
initially, designed to support multiple vaults later.

------------------------------------------------------------------------

## 1. Project goals and scope

Build a small, security-focused personal password manager. Prioritize
sound key management, authenticated encryption, safe storage, and
reliable recovery over a large feature set.

### Initial scope

-   Create, unlock, and lock a vault using a master password.
-   Store credentials locally in SQLite.
-   Encrypt sensitive fields individually.
-   Add, view, edit, delete, and search credentials.
-   Generate strong passwords.
-   Reveal or copy a password only when requested.
-   Create and restore encrypted backups.
-   Automatically lock after inactivity.

### Explicitly out of scope for the first version

-   Cloud sync or online accounts.
-   Browser extensions.
-   Multiple-vault user interface (but keep the data model
    multi-vault-ready).
-   Biometrics / Windows Hello.
-   Automatic imports from other password managers.
-   Background services.
-   Plaintext CSV export (consider a carefully warned export feature
    later).

------------------------------------------------------------------------

## 2. Architecture

``` text
React + TypeScript UI
        |
        | Narrow, explicitly defined Tauri commands
        v
Rust application layer
        |
        +-- Vault and key management
        +-- Record encryption/decryption
        +-- Credential operations and search
        +-- Clipboard operations
        +-- Backup and restore
        |
        v
SQLite database (local)
```

### Responsibilities

**React / TypeScript** - Render the interface and collect user input. -
Display only the data required by the current screen. - Never derive,
store, or handle vault encryption keys. - Do not persist decrypted
credentials in browser storage.

**Rust** - Own all cryptographic operations and key material. - Validate
inputs and enforce vault lock state. - Perform database reads, writes,
searches, backup, and restore. - Decrypt only the fields needed for an
operation. - Manage copying sensitive values to the Windows clipboard.

**SQLite** - Store vault metadata, key slots, and individually encrypted
record fields. - Use transactions for multi-step changes. - Never store
sensitive values in plaintext columns, logs, or plaintext search
indexes.

------------------------------------------------------------------------

## 3. Cryptographic design

### Vault keys

-   Generate a cryptographically secure random 256-bit Data Encryption
    Key (DEK) for each vault.
-   Derive a Key Encryption Key (KEK) from the master password using
    Argon2id with a unique random salt and recorded parameters.
-   Use the KEK to wrap the DEK with authenticated encryption.
-   Keep unwrapped keys in Rust memory only while the vault is unlocked.
-   Use best-effort zeroization when keys and decrypted buffers are no
    longer needed.

### Record encryption

Preferred initial authenticated-encryption construction:
**XChaCha20-Poly1305**.

-   Encrypt sensitive fields individually, including title/service name,
    URL, username, password, notes, and other sensitive metadata.
-   Generate a fresh random nonce for every encryption operation. Never
    reuse a nonce with the same key.
-   Store the nonce with its corresponding ciphertext.
-   Authenticate record context as Additional Authenticated Data (AAD),
    including the vault ID, record ID, field identifier, and
    format/version information.
-   Validate authentication before accepting decrypted plaintext.
-   Keep only the minimum technical metadata outside encryption, such as
    identifiers and fields required to locate and version encrypted
    values.

XChaCha20-Poly1305 is the current preferred choice, not a claim that
AES-256-GCM is insecure. Confirm crate maintenance, compatibility, and
security advisories before implementation.

### Key slots

Use a `vault_keys` table to support more than one way to unlock a vault
in the future.

Initially create one master-password key slot. A future recovery-key
slot can wrap the same DEK without re-encrypting every credential.

Key-slot metadata should identify the slot type, KDF, KDF parameters,
salt, wrapping algorithm, nonce, and wrapped DEK. Never store a
plaintext master password, KEK, or DEK.

### Password changes and key rotation

Distinguish two operations:

1.  **Normal master-password change:** derive a new KEK using a fresh
    salt and rewrap the existing DEK.
2.  **DEK rotation:** generate a new DEK and re-encrypt every record.
    Offer this as a separate security operation, especially if the old
    DEK may have been exposed.

Rewrapping or rotating keys does not retroactively make old backups
inaccessible to someone who already has the old password/key material.
Explain backup implications and provide a backup-retention policy.

------------------------------------------------------------------------

## 4. SQLite data model

Start with a small schema and add migrations only when needed.

Proposed logical tables:

### `vaults`

-   Vault ID
-   Format/schema version
-   Creation and update timestamps
-   Minimal non-sensitive vault metadata

### `vault_keys`

-   Key-slot ID
-   Vault ID
-   Slot type
-   KDF identifier and parameters
-   KDF salt
-   Wrapping algorithm
-   Nonce
-   Wrapped DEK

### `credentials`

-   Record ID
-   Vault ID
-   Encrypted title and its nonce
-   Encrypted URL and its nonce
-   Encrypted username and its nonce
-   Encrypted password and its nonce
-   Encrypted notes and its nonce
-   Record format/version and minimal technical metadata

The exact physical schema may use a reusable encrypted-field
representation if that remains simple and maintainable. Do not create a
generic framework prematurely.

Do not store plaintext titles, URLs, usernames, notes, passwords, or
plaintext search indexes in SQLite. Do not put sensitive values in logs
or error messages.

------------------------------------------------------------------------

## 5. Search and memory handling

To make search usable without a plaintext database index:

-   On unlock, Rust may decrypt the summary fields needed for listing
    and search (for example, title, URL, and username).
-   Keep those summaries in Rust-owned memory, not persistent frontend
    storage.
-   Perform filtering/search in Rust and return only the results needed
    by the UI.
-   Decrypt passwords and notes only when the user explicitly reveals,
    copies, or opens them.
-   Clear decrypted buffers and cached summaries on lock, using
    best-effort zeroization.

Zeroization is best effort: copies can exist in allocator, runtime,
operating-system, or UI memory. Do not promise perfect erasure.

------------------------------------------------------------------------

## 6. Clipboard and desktop protections

-   Perform clipboard writes from Rust, not through frontend JavaScript.
-   On Windows, set clipboard formats/flags that request exclusion from
    clipboard history and cloud synchronization where supported.
-   Clear the clipboard after a short configurable interval, as a
    best-effort measure.
-   Explain that clipboard managers, other applications, or malware may
    still capture copied data.
-   Use a strict Content Security Policy (CSP).
-   Bundle assets locally; do not load remote scripts, fonts, images, or
    other runtime assets.
-   Restrict Tauri capabilities and IPC to explicitly defined commands.
-   Do not expose arbitrary shell execution, unrestricted filesystem
    access, or arbitrary SQL execution to the frontend.
-   Keep npm dependencies minimal, pinned through the lockfile, and
    reviewed before updates.

------------------------------------------------------------------------

## 7. Backup and restore

### Initial backup approach

-   Use SQLite's Online Backup API to create a consistent snapshot of
    the active database.
-   The database contains encrypted sensitive fields and wrapped DEKs,
    so a second encryption layer is not required for the initial backup
    design.
-   Never copy a live SQLite database file naively if WAL mode is in
    use.
-   Verify a backup by opening it and validating its structure and
    ability to unlock/decrypt test records before offering it as a valid
    restore point.
-   Before restoring, preserve the current database as a `.bak` file.
-   Restore safely and atomically where practical; do not replace the
    current vault with an unverified backup.
-   Explain that a backup may require the master password/key slot that
    existed when the backup was made.

### Later enhancement

If hiding SQLite structure, record counts, and per-record sizes in
backup files becomes a requirement, add an encrypted backup package that
encrypts the complete SQLite snapshot. This is separate from primary
storage and should not be added until the requirement justifies the
extra key-management and implementation complexity.

### Exports

Exports are different from backups. A future export feature may create
portable credential files, but plaintext export is dangerous and must
require explicit confirmation and a clear warning. It is not part of the
first version.

------------------------------------------------------------------------

## 8. Development phases

### Phase 1 --- Windows and VS Code foundation

-   Check Node.js, npm, Rust, Cargo, and the Windows MSVC target.
-   Check Tauri's Windows prerequisites, including Microsoft C++ Build
    Tools and WebView2.
-   Configure VS Code for TypeScript/React and Rust development.
-   Create a minimal Tauri 2 + React + TypeScript project.
-   Run it locally and confirm the desktop window opens.
-   Initialize version control and a basic `.gitignore`.

**Completion criterion:** the starter desktop app runs successfully on
Windows from VS Code.

### Phase 2 --- Rust application structure and restricted IPC

-   Establish small Rust modules for commands, vault management, crypto,
    database, and backup.
-   Define narrow Tauri commands.
-   Configure capabilities and CSP.
-   Keep frontend and backend responsibilities separate.

**Completion criterion:** the frontend can call a small, explicitly
allowed Rust command; no crypto is implemented in the frontend.

### Phase 3 --- SQLite and vault foundation

-   Add SQLite and schema versioning/migrations.
-   Implement vault creation and vault IDs.
-   Generate a random DEK.
-   Implement Argon2id derivation and DEK wrapping.
-   Implement create, unlock, and lock flows.
-   Add key-slot storage with one master-password slot.

**Completion criterion:** a vault can be created, closed, and unlocked;
incorrect passwords are rejected.

### Phase 4 --- Per-record encryption

-   Implement XChaCha20-Poly1305 using a maintained Rust crate.
-   Implement unique nonce generation and AAD binding to vault, record,
    field, and format version.
-   Encrypt every sensitive credential field before it reaches SQLite.
-   Implement authenticated decryption and tamper detection.
-   Add tests for wrong keys, modified ciphertext, wrong AAD, and nonce
    handling.

**Completion criterion:** credentials are stored encrypted, and
tampering or context substitution is detected.

### Phase 5 --- Credential management

-   Add, view, edit, and delete credentials.
-   Load and search decrypted summaries in Rust memory.
-   Decrypt passwords and notes only on demand.
-   Add password generation.
-   Add secure reveal/copy flows.

**Completion criterion:** normal password-manager workflows work without
plaintext sensitive data being persisted.

### Phase 6 --- Locking, clipboard, and hardening

-   Add inactivity auto-lock and explicit lock.
-   Clear Rust-side decrypted caches on lock.
-   Implement Rust-managed clipboard writes and Windows exclusion flags.
-   Add best-effort clipboard clearing.
-   Review CSP, Tauri capabilities, dependencies, logs, and error
    handling.

**Completion criterion:** the application locks predictably and
minimizes unnecessary exposure of decrypted data.

### Phase 7 --- Backups and recovery

-   Implement SQLite Online Backup API snapshots.
-   Verify backup integrity and unlockability.
-   Implement safe restore with preservation of the current vault.
-   Test interrupted backup/restore operations.
-   Document master-password and old-backup implications.

**Completion criterion:** a backup can be validated and restored without
risking silent replacement by a corrupt file.

### Phase 8 --- Testing and Windows release

-   Test wrong master password, corrupted database, modified ciphertext,
    missing key slots, and interrupted writes.
-   Test DEK rewrapping and full DEK rotation separately.
-   Test backup/restore across application versions.
-   Review dependency advisories and build configuration.
-   Package and test a Windows installer.

**Completion criterion:** the app builds and installs on Windows, with
documented limitations and passing security-focused tests.

------------------------------------------------------------------------

## 9. Working rules for the project

-   Work one small step at a time.
-   Use VS Code as the editor and its integrated PowerShell terminal for
    commands.
-   Do not add dependencies until a phase requires them.
-   Do not create extra files or make large structural changes without
    discussing them first.
-   Explain the purpose of commands before asking the user to run them.
-   Verify each phase before proceeding.
-   Prefer maintained, well-reviewed Rust crates and check current
    advisories before choosing dependencies.
-   Never claim the app is secure solely because it uses modern
    cryptography; implementation, operating-system security, and testing
    matter.

------------------------------------------------------------------------

## 10. Immediate next action

Begin with Phase 1. In the VS Code integrated terminal, run these
commands individually and share their output:

``` powershell
node --version
npm --version
rustc --version
cargo --version
rustup target list --installed
```

Do not install or update anything until the results have been checked.
Then verify the Windows C++ Build Tools and WebView2 prerequisites
before creating the Tauri project.
