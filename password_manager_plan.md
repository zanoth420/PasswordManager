# Password Manager — Project Source of Truth

**Status:** Windows UI redesign complete through UI P4. The independent security review remains outstanding. Keep another primary store for real passwords.
**Platform:** Windows desktop  
**Stack:** Tauri 2, React + TypeScript, Rust, SQLite  
**Repository:** `PasswordManager`  
**Last reviewed:** 2027-01-01

> This is the single authoritative project document. It contains the product scope, security architecture, implementation status, decisions, and next steps. Do not maintain a second overlapping roadmap or technical progress document; update this file when implementation or priorities change. (It replaces the older `password_manager_development_plan.md`, which has been removed.)

## 1. Product goal and boundaries

Build a small, local-first Windows password manager as a security-focused learning and portfolio project. Vault data stays on the local machine. There is no cloud sync, online account, or online authentication.

The first useful release is a text-only credential vault. Keep the product deliberately small: reliable storage, recovery, and a defensible application security boundary matter more than convenience extras.

The owner intends to use the app personally first and may consider open-source and commercial distribution later. Core functionality must remain available without purchasing additional hardware. Physical security keys are an option for future discussion as an additional layer of protection.

**Important use limitation:** Core features, the P0 hardening baseline, and the P5 verification work (dependency review, security tests, Argon2id benchmark, schema versioning, internal security review, installer build) are complete. The **independent security review has not happened**. The internal review was done by the same author/reviewer, so it is not independent and does not certify the application. Until an independent review is done and its findings addressed, keep an established password manager such as KeePassXC as the primary store and do not use this application as the only copy of real passwords. Passing project tests is not a security certification.

### Explicit scope decisions

- No voice biometrics. Voice matching is vulnerable to replay, cloning, and synthetic-voice attacks, adds attack surface, and offers little value while the master password remains the cryptographic root.
- No video or large-file attachments. This is outside the intended product scope; chunked encryption, streaming, and backup complexity would be a separate product direction.
- Photo/document attachments are not part of the committed roadmap. Reconsider only if a concrete need emerges, after core security and recovery are complete.
- No cloud sync, online accounts, browser extension/autofill, credential sharing, background service, or automatic import in the initial product.
- No multi-vault management UI initially, although the data model is multi-vault-ready. Multi-vault is being considered as a post-P5 project; it would need schema changes (vault names), discovery/creation changes, and backup/restore redesign (restore currently checks only the first vault).
- No plaintext exports by default. Any future export must be explicit, warned, and designed separately from backups.
- Windows Hello could be evaluated later as an optional OS-mediated convenience feature, but it is not currently planned and must not replace the master-password/key hierarchy without a careful design.

## 2. Technology stack

| Layer | Choice (resolved versions) |
|---|---|
| Desktop shell | Tauri 2 (`tauri` 2.12.5, WebView2 via `wry` 0.57.2) |
| Frontend | React 19 + TypeScript 6, Vite 8 |
| Backend | Rust (edition 2024) |
| Local storage | SQLite via `rusqlite` 0.41.1 (`libsqlite3-sys` 0.39.1, bundled SQLite 3.54.1) |
| Password KDF | Argon2id (`argon2` 0.5.3), default 64 MiB / t=3 / p=1 |
| Authenticated encryption | XChaCha20-Poly1305 (`chacha20poly1305` 0.10.1) |
| Randomness | OS-backed `OsRng` via `rand` 0.8.8 |
| Secret-memory handling | `zeroize` 1.9.1 where practical |
| IDs | UUID v4 |
| Plugins | `tauri-plugin-dialog` 2.8.4, `tauri-plugin-clipboard-manager` 2.5.0 |

Do not add dependencies without a clear need. No dependencies were added, removed, or upgraded during P5.

### Backend structure

- `src-tauri/src/lib.rs`: module declarations and `run()` only. Registers the navigation guard, dialog and clipboard plugins; opens the database and runs `initialize_schema` at startup.
- `src/commands/`: thin Tauri IPC wrappers, `vault.rs`, `credentials.rs`, `backup.rs`, `generator.rs`. Each acquires locks in the fixed order **session, then database**, and maps errors to user-facing strings.
- `src/crypto/`: `keys.rs` (DEK/salt generation, `Argon2Params`, supported-parameter list, `derive_wrapping_key`) and `encryption.rs` (DEK wrapping with AAD).
- `src/vault/`: `creation.rs` (vault creation, master-password policy), `unlocking.rs`, `password_change.rs`.
- `src/credentials/`: `model.rs` (types, field limits), `encryption.rs` (per-record AEAD), `storage.rs` (CRUD).
- `src/backup.rs`: snapshot, backup format v1/v2, validation, database replacement/rollback, atomic backup writes.
- `src/database/`: `connection.rs` (pragmas) and `schema.rs` (schema versioning and migrations).
- `src/state/`: `AppState` and `VaultSession` (DEK held in `Zeroizing`).
- `src/navigation.rs`: webview navigation guard plugin.
- `src/password_generator.rs`: password generation logic (testable; the command wraps it).
- `src-tauri/examples/argon2_benchmark.rs`: release-mode benchmark of every supported Argon2 setting (`cargo run --release --example argon2_benchmark`).
- `src-tauri/tests/`: 10 integration test files (see §8).

### Frontend structure

- `src/App.tsx` owns loading, vault discovery, creation, unlock and lock. It wires the hooks to the screens and selects the credential list or details. `AppShell` owns navigation within the unlocked session and the list scroll position.
- `src/screens/` contains `LoadingScreen`, `AuthScreen`, `VaultScreen` (All passwords), `CredentialDetailsScreen` and `SettingsScreen`. The shell renders `PasswordGenerator` directly in its own workspace.
- `src/components/` contains the shell, `TopBar` and shared `Brand`, credential cards and icons, the add/edit `CredentialForm`, and forms for password changes, backups and restore. Shared controls include `TextField`, `PasswordField`, form panels and actions, messages and empty states.
- `src/hooks/` separates credential operations (`useCredentials`), backup and restore (`useBackups`), master-password changes (`useMasterPasswordChange`), clipboard handling (`useClipboard`) and inactivity locking (`useAutoLock`).
- `src/utils/passwordPolicy.ts` mirrors the Rust minimum for new master passwords. `passwordFeedback.ts` provides length and confirmation feedback and recognises specific password rejection messages. `errors.ts` formats Tauri errors for callers that use it.
- Styling uses plain CSS. `src/styles/theme.css` defines shared tokens and controls, `src/App.css` defines responsive shell and screen layouts, and `src/components/PasswordGenerator.css` styles the Generator.

## 3. Security architecture

### 3.1 Key hierarchy and Argon2id

- Generate a cryptographically random 256-bit Data Encryption Key (DEK) per vault.
- Derive a 256-bit Key Encryption Key (KEK) from the master password using Argon2id (v0x13) and a unique random 16-byte salt.
- Use the KEK to wrap the DEK with XChaCha20-Poly1305.
- Use the DEK to encrypt each credential payload independently.
- Never persist the master password, plaintext DEK, or derived KEK.
- Keep key derivation, wrapping, encryption, and decryption in Rust. Never expose keys to React/JavaScript.

**Argon2id parameters** (`crypto/keys.rs`):

- New key records and backups use **`CURRENT_ARGON2_PARAMS` = 64 MiB, t=3, p=1**. This was chosen by the owner in P5 after benchmarking (§9.2); it replaced 256 MiB / t=4, which commit `c63d5cb` had introduced.
- `SUPPORTED_ARGON2_PARAMS` = [64 MiB/t=3/p=1, 256 MiB/t=4/p=1]. Each key record stores its own parameters, and **unlock derives with the stored parameters** after checking them against this list. Anything not on the list is rejected before derivation, so a modified database cannot request an arbitrarily expensive derivation. `derive_wrapping_key` itself also refuses unsupported parameters.
- Never remove an entry from the supported list while vaults or backups may still use it. To change the default, add the new setting to the list and point `CURRENT_ARGON2_PARAMS` at it.
- A master-password change writes the current parameters, which also upgrades older records.
- The 256 MiB setting took about 5.4× as long per derivation on the benchmark machine (§9.2). The 64 MiB default exceeds the OWASP minimum cited in P5 (19 MiB, t=2, p=1) and matches the memory and iteration counts of the RFC 9106 memory-constrained recommendation. Master-password strength matters with either setting.

**Master-password policy:** a new master password (vault creation or password change) must be at least **12 characters**, counted as characters rather than bytes. This is enforced in Rust (`vault::validate_new_master_password`) and mirrored in the UI. Unlocking never checks length, so existing vaults with shorter passwords still open.

### 3.2 Record encryption and AAD

The full serialized credential payload is encrypted: title, website, username, password, and notes. Each record uses XChaCha20-Poly1305 with a fresh random 24-byte nonce. AAD (`PasswordManager|Credential|v1|`, length-prefixed) binds the ciphertext to its vault ID and credential ID. The wrapped DEK has separate AAD (`PasswordManager|VaultKey|v1|`) binding its vault ID and key slot.

The SQLite database retains only minimum technical metadata in plaintext, including identifiers and timestamps. Consequently, timestamps, record counts, database structure, and some operational metadata may be visible in a copied database. The encrypted credential payloads and wrapped DEKs remain ciphertext. Timestamps and row existence are **not authenticated**. An attacker with write access to the database could delete records, or replace a credential with an older ciphertext of the same credential, without detection (accepted limitation F5-11).

Never put plaintext credentials in database columns, persistent indexes, logs, errors, filenames, temporary files, **or webview form-autofill storage** (see §3.5). Do not return unauthenticated plaintext if authentication fails. Version encrypted formats so future migrations can be explicit.

### 3.3 Actual retrieval and search behavior

**Current implementation (be accurate about this):** `list_credentials` decrypts every credential sufficiently to construct safe summaries (title, website, username), returns those summaries to React, and the frontend filters them in memory. Passwords and notes are not part of the list summaries. Opening one item calls `get_credential` to retrieve its full decrypted payload.

`list_credentials` returns `{ credentials, unreadableCount }`. A record that fails authentication or decoding is **skipped and counted** rather than failing the whole list, and the vault screen shows "N records could not be read". No data from an unreadable record is returned. Database errors still fail the call.

This is acceptable for a small personal vault, but it does not meet the earlier ideal of doing search in Rust or decrypting only the records needed by an operation. The documentation must not claim otherwise. Revisit this only if vault size or threat analysis justifies a Rust-side search design. Do not add a persistent plaintext search index.

### 3.4 Unlock, lock, and memory

- On unlock, Rust derives the KEK and unwraps the DEK. The Argon2 commands (`unlock_vault`, `create_vault`, `change_master_password`) run on a background thread (`#[tauri::command(async)]`), so the window does not freeze during derivation.
- The DEK remains in a Rust-owned session while unlocked.
- On lock, drop the session (the DEK is zeroized) and clear frontend credential state as normal application hygiene.
- **On startup, the frontend calls `lock_vault` before showing the unlock screen.** This fixed a bug where a webview reload (F5, or a webview process restart) showed the locked UI while the Rust session still held the key, unlocking failed with "already unlocked", and auto-lock was not running.
- Never log passwords, keys, notes, or decrypted records (verified in P5: no `println!`/`dbg!` in Rust, no `console.*` in the frontend).
- `Zeroizing` is used for key material and some temporary byte buffers.
- The `Credential` type does not derive `Debug` or `Clone`, reducing accidental logging and copying of decrypted values.
- Decrypted credential fields are ordinary Rust `String`s and frontend values are JavaScript strings. Guaranteed erasure is not provided.

Do not prioritize elaborate React-state wiping as a defense against same-user malware; it cannot protect against a compromised process or operating system. Zeroization is best effort and cannot guarantee that every copy is erased.

### 3.5 Tauri webview security baseline

The P0 hardening pass covered CSP, capabilities/plugin permissions, the command surface, navigation, development-only settings, and normal flows. Webview IPC is restricted to the application's own commands (commit `d4dc676`). P5 verified and extended it:

- **Production CSP:** `default-src 'self'`; `script-src 'self'`; `style-src 'self'`; `connect-src ipc: http://ipc.localhost`; `img-src 'self' data:`; `object-src 'none'`; `base-uri 'self'`; `form-action 'self'`; `frame-ancestors 'none'`. There is no `unsafe-inline` or `unsafe-eval` (`devCsp` relaxes these for the dev server only).
- **Command access control:** commands not declared in `build.rs` are denied to the webview because the app declares a command manifest (verified in tauri 2.12.5 `webview/mod.rs:2080`). Remote origins cannot invoke app commands. The unused `is_vault_unlocked` command was removed in P5.
- **Navigation guard (P5, F5-04):** Tauri allows navigation to any URL by default and CSP does not cover top-level navigation. `navigation.rs` allows only `tauri://localhost`, `http(s)://tauri.localhost`, and `http://localhost:1420` in debug builds. Verified in the release build (the app loads; a dragged-in link does not navigate).
- **Form autofill disabled (P5, F5-01):** WebView2 general autofill had stored 40 plaintext entries (credential titles, usernames, websites) in `%LOCALAPPDATA%\com.omarr.passwordmanager\EBWebView\Default\Web Data`. Fixed with `"generalAutofillEnabled": false` in `tauri.conf.json` and `autoComplete="off"` on credential and search fields; the existing data was purged. Verified: 0 rows in all autofill tables after use, in both the dev and installed builds. WebView2 password autosave was already off (0 saved logins).
- **Devtools** are off in release builds (wry default; the `devtools` feature is not enabled). Verified in the installed build.
- **Clipboard permissions:** `clipboard-manager:allow-write-secret`, `allow-read-text` (needed for conditional clearing), `allow-clear`. `writeSecret` marks entries as excluded from clipboard monitors, Windows Clipboard History, and cloud clipboard (verified in arboard `windows.rs`). Script running in the webview could still read clipboard text (F5-06).

A script injection/XSS in the trusted webview could still invoke the commands exposed to it. Continue treating CSP, capability configuration, narrow command design, navigation restriction, and Rust-side input validation as layered controls. No XSS path was found in P5 (React escaping, no `innerHTML`/`dangerouslySetInnerHTML`, no rendered links).

### 3.6 Master-password change

This is a required core recovery/key-management feature. It rewraps the existing DEK rather than re-encrypting every credential:

1. Validate the new password (non-empty, at least 12 characters) before any derivation.
2. Authenticate with the current master password and unwrap the existing DEK in Rust.
3. Generate a fresh salt and derive a new KEK from the new master password with the current Argon2 parameters.
4. Wrap the same DEK with the new KEK and a fresh nonce.
5. Update the key record in a transaction; a failure leaves the original record and password intact.

Tests (P5) cover: DEK preservation; wrong current password; empty and too-short new passwords; tampered salt, nonce, key slot and Argon2 fields (record left byte-identical); database update failure (old password still works, new does not); credentials still decrypting after a change; a fresh salt, nonce and current parameters in the new record; upgrade of a 256 MiB record to the current parameters.

DEK rotation is a separate operation and is not needed for ordinary password changes. A password change does **not** make old backups or restore recovery copies inaccessible to the old password (see §5 and F5-02).

## 4. Database and persistence

SQLite is stored in the operating-system application-data directory (`%APPDATA%\com.omarr.passwordmanager\password_manager.sqlite3`), not the source repository. Configuration: `foreign_keys=ON`, `journal_mode=WAL`, `synchronous=FULL`, `secure_delete=ON`, `temp_store=MEMORY`, five-second busy timeout. `secure_delete` is not a guarantee of erasure from SSDs, backups, or all storage layers.

### 4.1 Schema snapshot (schema version 1)

| Table | Columns | Keys / indexes |
|---|---|---|
| `vaults` | `id` TEXT PK, `created_at` INTEGER NOT NULL (Unix seconds) | PK |
| `vault_keys` | `id` TEXT PK, `vault_id` TEXT NOT NULL, `key_slot` TEXT NOT NULL, `salt` BLOB, `nonce` BLOB, `wrapped_key` BLOB, `argon2_memory_cost` / `argon2_iterations` / `argon2_parallelism` INTEGER, `created_at` INTEGER (all NOT NULL) | FK `vault_id` → `vaults(id)` ON DELETE CASCADE; `UNIQUE(vault_id, key_slot)` |
| `credentials` | `id` TEXT PK, `vault_id` TEXT NOT NULL, `encrypted_data` BLOB, `nonce` BLOB, `created_at` / `updated_at` INTEGER (all NOT NULL) | FK `vault_id` → `vaults(id)` ON DELETE CASCADE; `idx_credentials_vault_id` |

The tables do not use SQLite's strict typing and have no CHECK constraints; blob lengths and parameter values are validated in Rust when read. Unlock and password change look up `vault_keys` by `vault_id` only, which would be ambiguous if a second key slot (e.g. recovery key) were added (F5-15).

### 4.2 Schema versioning and migration policy

Implemented in `database/schema.rs`:

1. **Version marker:** `PRAGMA user_version`; `SCHEMA_VERSION = 1`. A database at 0 (created before markers existed) is stamped as 1 without data changes; an empty database is created at 1.
2. **Numbering:** `MIGRATIONS` is an ordered list of `(version, SQL)`, where version N upgrades N−1 to N. A compile-time assertion enforces consecutive numbering ending at `SCHEMA_VERSION`. Never edit a shipped migration; add a new one. No destructive migrations of vault keys or credential data.
3. **Execution:** at startup, each migration runs in one transaction together with its `user_version` update.
4. **Failure:** the transaction rolls back, the version is unchanged, and the app does not start on a half-migrated schema.
5. **Newer schema:** a `user_version` above `SCHEMA_VERSION` (or negative) is refused and the database is left untouched. (Current limitation: the app then fails to launch without a user-facing message.)
6. **Backups:** snapshots carry their `user_version`. Restore rejects newer schemas and accepts older ones, then runs `initialize_schema` immediately after installation so they are stamped or migrated.
7. **Testing:** `tests/schema_tests.rs` covers creation, idempotency, stamping, refusal of newer and negative versions, ordered single application, full rollback of a failing migration, and stopping after a failure.
8. **Deferred until the first real migration:** copy the database file before migrating.

## 5. Backup and restore

The backup is an **encrypted backup package containing a consistent SQLite database snapshot**. Credential payloads and wrapped vault keys are already encrypted in SQLite; the complete snapshot is additionally encrypted as a package, protecting database contents and metadata while the file is stored or transferred.

- Create a consistent snapshot through SQLite's Online Backup API (verified with a file-backed WAL database whose data was still in the WAL); do not blindly copy a live WAL database.
- Encrypt with XChaCha20-Poly1305 using a key derived from the backup password with Argon2id; the whole header is authenticated as AAD. The backup password must be the vault's master password.
- **Format v2 (current, written by P5 builds):** `PMBACKUP` | version 2 | Argon2 memory | iterations | parallelism (big-endian u32) | salt (16) | nonce (24). Unsupported Argon2 settings in a header are rejected before key derivation.
- **Format v1 (read only):** `PMBACKUP` | version 1 | salt | nonce, with no stored settings. v1 is read as 256 MiB / t=4 / p=1, which matches every v1 backup made since commit `c63d5cb`. v1 backups created before `c63d5cb` (64 MiB / t=3) are **not readable**; the owner chose not to add a fallback. Older app builds cannot read v2.
- Validate SQLite integrity (`quick_check`), schema version, required columns, and foreign keys after decryption, and verify that the supplied password unlocks the vault inside the snapshot before replacing anything.
- Bound backup-file reads to 512 MiB plus one byte, rejecting oversized files.
- Restore requires the vault to be locked, checkpoints WAL, closes the connection, writes the snapshot to a temporary file, keeps the existing database as a recovery copy, installs the snapshot, reopens it, and brings it to the current schema version. On failure, it rolls back to the previous database.
- Restore errors are shown as plain messages (wrong password or modified file, unsupported or newer backup, invalid database, too large) without internal details.
- **Recovery copies are kept indefinitely** (`.password_manager.sqlite3.recovery.*.sqlite3` in the app-data folder). Each is a full vault encrypted under the master password current at that time, so an old password keeps working on them after a password change (F5-02, deferred by the owner).
- A backup does not recover a forgotten master password.

## 6. Current IPC surface

Registered commands (13): `create_vault`, `get_existing_vault`, `unlock_vault`, `lock_vault`, `change_master_password`, `create_credential`, `list_credentials`, `get_credential`, `update_credential`, `delete_credential`, `create_backup`, `restore_backup`, `generate_password`. Each has an `allow-*` permission in `capabilities/default.json`.

- Credential commands require an unlocked session and operate within the active vault.
- `list_credentials` returns `{ credentials: CredentialSummary[], unreadableCount }`.
- Backup and restore use native file dialogs and the Rust backend.
- `unlock_vault`, `create_vault` and `change_master_password` run on a background thread.
- Keep lock acquisition order consistent (session, then database) wherever both locks are required; P5 verified this in every command.
- The password generator uses `OsRng`, unbiased `Uniform` sampling, a guaranteed character from each selected category, and an `OsRng` shuffle; length 8–64.
- Do not add broad-purpose IPC commands.

## 7. Roadmap and priority order

### P0 — Webview and IPC security baseline

**Baseline implemented and checked; extended in P5 (§3.5).** Not an independent audit.

- [x] Review and harden the Tauri webview CSP configuration.
- [x] Review `src-tauri/capabilities/` and narrow plugin permissions.
- [x] Review the registered command surface; keep commands purpose-specific with Rust-side validation and session requirements.
- [x] Review navigation, external URL handling, asset access, and development-only settings. (P5 found that external navigation was still allowed by default and added the navigation guard.)
- [x] Rebuild and exercise normal application flows after the changes.

### P1 — Credential operations

**Done and manually checked.**

- [x] Credential editing UI using `update_credential`.
- [x] Credential deletion UI using `delete_credential`, with explicit confirmation.
- [x] Validate inputs, refresh the list, and handle cancel paths.
- [x] Manually exercise normal create, open, edit, delete, and lock flows.

### P2 — Recovery and key management

**Implemented and tested.**

- [x] Consistent SQLite snapshot creation through the SQLite Backup API.
- [x] Encrypted backup package using Argon2id and XChaCha20-Poly1305.
- [x] Validate backup integrity, schema, and foreign keys.
- [x] Verify restore password against the vault inside the backup.
- [x] Preserve the current database during replacement and support rollback/recovery.
- [x] Bound backup-file reads and reject oversized files.
- [x] Change master password by rewrapping the same DEK. The current form is in Settings → Security.
- [x] Test wrong passwords, tampered/invalid backups, database replacement, and rollback.

### P3 — Session protection

**Implemented and manually tested** (re-tested after the hook extraction and in the installed build).

- [x] Five-minute inactivity auto-lock.
- [x] Reset the inactivity timer on mouse, keyboard, scroll, touch, and wheel activity.
- [x] Check elapsed time when the app becomes visible again (backgrounded/minimized time can trigger a lock on return).
- [x] Timeout locks the vault and returns the UI to the locked state.
- [x] Manually test inactivity and background/minimized behavior.

### P4 — Convenience features

**Implemented and manually tested; generator now has automated tests (P5).**

- [x] Password copying through the clipboard-manager plugin (`writeSecret`).
- [x] Clear the copied password after 30 seconds if still present; preserve newer clipboard content.
- [x] Clear the copied password on lock; keep the timeout active when navigating.
- [x] Manually test copy/paste, timeout clearing, newer-content preservation, lock clearing, and navigation.
- [x] Rust-side generator with OS-backed randomness, unbiased selection, and secure shuffling.
- [x] Generator controls for length, categories, and ambiguous-character exclusion; copy and prefill.
- [x] Manually test generator scenarios.

Clipboard clearing is best effort: another process may read the clipboard before it is cleared, identical replacement text cannot always be distinguished, and abrupt termination or a webview reload within 30 seconds prevents cleanup.

### P4.5 — Frontend consistency and structure

**Done and visually checked (2026-11-17).**

- [x] Single design system (`styles/theme.css`); consistent top bar; danger styling for delete actions.
- [x] Reorganised the vault header and secondary toolbar. At this checkpoint the Generator was collapsible. UI P1 subsequently gave it a dedicated workspace.
- [x] Reusable components; one `CredentialForm` for add and edit.
- [x] Clipboard, auto-lock, and master-password-change logic moved from `App.tsx` into hooks.

### P5 — Verification and release readiness

**Complete except the independent review (2026-11-17).** Work committed in `a8ca178`; details in §9.

- [x] **Dependency and advisory review:** `cargo audit` 0 vulnerabilities (2 accepted Linux-only warnings); `npm audit` 0. No dependency changes.
- [x] **Security-test gaps closed:** 44 → 101 integration tests (generator, password change, record integrity, backup/restore, Argon2 compatibility, schema versioning, navigation, password policy). Auto-lock and clipboard remain **manual-only** (no frontend test framework); the manual checks passed after the hook extraction and in the installed build.
- [x] **Argon2id benchmarked** on supported hardware; default set to 64 MiB / t=3 / p=1 by owner decision; stored-parameter unlock and backup format v2 implemented for compatibility.
- [x] **SQLite schema documented and versioning implemented** (`user_version`, migration runner, backup version checks).
- [x] **Internal adversarial security review** done; 6 findings fixed, 1 deferred, the rest accepted (§9.3). Not independent.
- [x] **Windows installer built and tested:** MSI installed and functionally tested; NSIS built but not installed; see §9.4 for limitations.
- [ ] **Independent security review** by someone other than the author/reviewer. **Outstanding**; required before treating the app as a trusted store.

### Next steps / open items

- Decide F5-02 (recovery-copy retention): keep only the newest copy and/or delete copies on master-password change.
- Independent security review, then address its findings.
- Discuss future security priorities separately with the owner. Evaluating stronger Argon2id settings requires further benchmarks, agreement on acceptable unlock latency and a compatibility plan (§3.1).
- Code-sign the installer (unsigned builds trigger SmartScreen warnings).
- Test the installer on a clean Windows machine; install and test the NSIS installer.
- Possible future improvements: Rust-side copy/clear of passwords (removes JavaScript plaintext and the clipboard read permission); backend-enforced idle timeout and lock on Windows sleep/session lock; single-instance enforcement (would need the single-instance plugin, a new dependency); user-facing error screen for an unsupported database version; exclude uppercase `I` from ambiguous characters.

### Deferred / not planned

- Voice biometrics: removed from roadmap.
- Video and large-file attachments: dropped from scope.
- Photo/document attachments: optional future reconsideration only.
- Windows Hello: possible future convenience exploration only.
- Multi-vault UI: under consideration as a post-P5 project (§1).
- Cloud sync, online accounts, browser extensions/autofill, imports, exports, and sharing remain out of scope unless explicitly reconsidered.

### Completed Windows UI redesign — 2026-12-31

UI P1–P4 identify the four redesign commits. The original development milestones above retain their P0–P5 numbering.

| UI checkpoint | Implemented behavior |
|---|---|
| UI P1 — Authenticated AppShell (`9b75b64`) | A shared header and persistent navigation surround the unlocked workspaces. The current header shows the Vault brand, an Unlocked indicator and a lock button. On wide windows, Lock vault also sits at the foot of the sidebar. At compact widths, navigation becomes a row and the header lock stays available. Generator has a dedicated workspace with actions to copy a password or prefill a new credential. |
| UI P2 — Credential cards and details (`60166f2`) | All passwords uses a compact vertical list of button cards with hover and visible keyboard-focus feedback. Each shows a title and one secondary line, preferring username over website. The width-constrained details view groups Account, Password and Notes, with reveal and copy controls. The workspace scrolls independently of navigation. Returning to the list restores its offset within the unlocked session. Using a generated password opens the new-credential form with its field in view. |
| UI P3 — Settings and tools (`8227c08`) | Settings collects maintenance operations previously on the vault screen. Security opens the master-password change form. Backups offers encrypted backup creation and restore. Restore begins in Settings and locks the session before invoking the backend restore command. About displays the application version imported from `src-tauri/tauri.conf.json`. |
| UI P4 — Authentication redesign (`fc42596`) | Create and unlock fill the window with an indigo Vault branding panel and an independently scrolling form. On narrow windows the brand becomes a compact header. The outer layout contains overflow, keeping fields and actions reachable in short windows. |

After the startup lock, vault discovery selects creation for a new database or unlock for an existing vault. Both forms autofocus the master-password field. Creation gives live length and confirmation feedback and warns that the master password cannot be recovered. Unlock accepts a nonempty password of any length. Missing or invalid inputs have field-level feedback. The current Rust unlock command returns a generic failure, which the form presents as an alert.

`PasswordField` provides show/hide controls in authentication, credential add/edit and master-password change. Toggling preserves the caret and focus. Key events detect Caps Lock and display a warning by the field. Backup and restore keep their existing masked inputs.

**Redesign verification.** The owner manually verified authentication, scrolling and list restoration, responsive layouts, credential operations, Generator, Settings, master-password changes, encrypted backups and restore on Windows. The owner also reported successful frontend builds and verified that separating Settings (UI P3) from authentication (UI P4) preserved the final source. Git records the two checkpoints as consecutive commits. The build and source comparisons are distinct from the manual UI checks. The dated Rust tests, audits and installer checks below belong to P5.

## 8. Historical implementation status — 2026-11-17 (P5)

| Area | Status | Evidence / notes |
|---|---|---|
| Tauri 2 + React/TypeScript Windows scaffold | Done and checked | Dev app and installed release build launch. |
| Git repository and GitHub remote | Done | `main` == `origin/main` at `a8ca178` (P5 phases 1–5). |
| Rust dependencies/build setup | Done and checked | Versions in §2; release profile: LTO, `codegen-units=1`, `opt-level=3`, `panic=abort`, `strip`. |
| SQLite connection/schema and safety settings | Done and checked | Schema version 1 with migration runner (§4). |
| DEK/KEK hierarchy and wrapped DEK | Done and checked | Argon2id 64 MiB/t=3/p=1 default; stored-parameter unlock; supported-list check. |
| Vault creation/discovery/unlock/lock | Done and checked | 12-character minimum for new passwords; startup lock after reload; Argon2 commands async. |
| Per-credential encryption and CRUD backend | Done and checked | Unreadable records skipped and counted in the list. |
| Frontend credential workflows | Done and manually checked | Including the installed build. |
| Frontend design system and component structure | Done and visually checked — P4.5 | |
| Backend module structure | Done and checked — P5 | `lib.rs` split into `commands/`, `navigation.rs`, `password_generator.rs`; code moved verbatim. |
| Encrypted backup creation and restore | Done and checked | Format v2 with Argon2 settings; v1 readable; schema-version checks; plain error messages. |
| Master-password change | Done and checked | Full failure-path test coverage (§3.6). |
| Webview hardening | Done and checked — P5 | Autofill disabled and purged; navigation guard; devtools off in release. |
| Inactivity auto-lock | Done and manually checked | Manual-only; frontend-enforced (F5-05). |
| Clipboard copy/clear | Done and manually checked | Manual-only; best effort (F5-06). |
| Password generator | Done and checked | 9 automated property tests. |
| Rust integration tests | Done and checked | 101 passed, 0 failed (breakdown below). |
| Frontend production build | Done and checked | `npm run build` (`tsc && vite build`) passes. |
| Windows installer | Built and tested with limitations — P5 | MSI tested; NSIS not installed; unsigned; dev machine only. |
| Independent security review | **Outstanding** | App is not suitable as the sole password store. |
| Secret-memory handling | Known limitation | Rust `String`/JavaScript strings; zeroization best effort. |

### Verification snapshot — 2026-11-17 (final P5 check on `a8ca178`)

- `cargo fmt --check`: clean. `cargo check --all-targets`: no warnings.
- `cargo test`: **101 passed, 0 failed**. backup 28, vault 21, credential crypto 13, password generator 9, crypto 8, schema 8, credential storage 6, navigation 3, session 3, vault discovery 2. Unit/doc targets contain zero tests.
- `npm run build`: passed.
- `cargo audit`: 0 vulnerabilities, 2 accepted warnings. `npm audit`: 0.
- Manual: auto-lock (idle, activity reset, minimized), clipboard (lock clear, 30-second clear, newer content kept, navigation), F5 reload, Phase 5 fixes, and the full installed-build checklist all passed (owner).
- These results are project verification only, not an independent security assessment.

### Git checkpoint — 2026-11-17

Pushed to `origin/main`:

- `a8ca178` — `Add P5 tests, Argon2 compatibility, schema versioning and security fixes`.
- `fb05c42`, `5caa6da`, `f5bc959` — frontend cleanup (P4.5).
- Earlier: `c63d5cb`, `bc613b5`, `d4dc676`, `2a5c293`, `02c3165`, `8727220`, `3d6865b`, `3a5004f`, `680b1cf`, `e087068`.

After that checkpoint, commit `2795a85` replaced `password_manager_development_plan.md` with this document.

## 9. P5 verification record

### 9.1 Dependency and advisory findings

`cargo audit` (cargo-audit 0.23.0, 1,509 advisories, 492 crates); `npm audit` (all and production-only).

| Package | Advisory | Severity | Dependency path | Affects Windows? | Fix available | Disposition |
|---|---|---|---|---|---|---|
| `proc-macro-error` 1.0.4 | RUSTSEC-2024-0370 | Warning (unmaintained) | `glib-macros`/`gtk3-macros` → `gtk` 0.18 → `muda`/`tao`/`wry` → `tauri` | No (not in the `x86_64-pc-windows-msvc` tree; compile-time only) | None | Accepted |
| `glib` 0.18.5 | RUSTSEC-2024-0429 | Warning (unsound) | `gtk`/`webkit2gtk`/`gio`/`soup3` → `wry`/`tao`/`muda` → `tauri` 2.12.5 | No (Linux-only stack) | `glib` ≥0.20, but incompatible with Tauri 2's gtk-rs 0.18 | Accepted; recheck when Tauri updates gtk-rs |

- No audit ignore file exists; no overrides added. npm: 0 vulnerabilities.
- Available major upgrades not taken (no advisories; API-breaking; crypto crates would need output-equivalence tests): `argon2` 0.6, `chacha20poly1305` 0.11, `rand` 0.10, `rusqlite` 0.43, TypeScript 7.
- `tauri-plugin-fs` is pulled in by `tauri-plugin-dialog`; no `fs:` permissions are granted to the webview.

### 9.2 Argon2id benchmark

`examples/argon2_benchmark.rs`, production `derive_wrapping_key`, release profile, test password, random salt per run, 3 warm-up + 20 measured runs, two processes. Machine: Intel i7-12700H (14 cores / 20 threads), 15.6 GiB RAM (7.3–8.7 GiB free), Windows 11 26200, AC power, "Turbo" power plan (best case; battery and balanced plans not measured).

| Setting | Median | Min – max | Peak memory increase |
|---|---|---|---|
| **64 MiB, t=3, p=1 (default)** | 85.6 / 91.2 ms | 83.5 – 116.1 ms | +64.2 MiB |
| 256 MiB, t=4, p=1 (supported) | 475.5 / 477.7 ms (earlier run 495.0) | 463.7 – 517.0 ms | +256.3 MiB |

Derivations per operation (sequential): unlock 1, create vault 1, change password 2, create backup 2, restore 2. `argon2` 0.5.3 is single-threaded, so p>1 adds no speed. Re-run the benchmark before supporting weaker hardware.

### 9.3 Internal security review findings

Internal review by the author/reviewer; **not independent**. Dependency behavior was verified in the dependencies' source code.

| ID | Severity | Finding | Disposition |
|---|---|---|---|
| F5-01 | High | WebView2 autofill stored credential titles/usernames/websites in plaintext (40 entries) | **Fixed** and purged; verified 0 rows |
| F5-02 | Medium | Restore recovery copies accumulate; old master password keeps working on them | **Deferred** (owner); open item |
| F5-03 | Medium | No minimum master-password length | **Fixed**: 12 characters (Rust + UI) |
| F5-04 | Low | External navigation allowed by default | **Fixed**: navigation guard; verified in release build |
| F5-05 | Low | Auto-lock enforced only in the frontend; no lock on Windows sleep/session lock | Accepted; future improvement |
| F5-06 | Low | Clipboard not cleared after reload/kill within 30 s; webview holds `read-text` | Accepted; future Rust-side copy |
| F5-07 | Low | One corrupted record failed the whole list | **Fixed**: skipped and counted |
| F5-08 | Low | Argon2 commands blocked the UI thread | **Fixed**: `command(async)` |
| F5-09 | Low | Restore errors exposed internal `Debug` output | **Fixed**: plain messages |
| F5-10 | Info | App exits without closing SQLite; WAL left un-checkpointed (durable) | Accepted |
| F5-11 | Info | Timestamps/row existence unauthenticated; deletion or stale-ciphertext replay undetected | Accepted |
| F5-12 | Info | Ambiguous-character set keeps uppercase `I` | Accepted; future tweak |
| F5-13 | Info | Decrypted values are plain Rust/JavaScript strings; IPC buffers not zeroized | Accepted (documented) |
| F5-14 | Info | Multiple app instances can run; restore fails safely on Windows file locks | Accepted |
| F5-15 | Info | Key-slot lookup by `vault_id` only | Accepted; fix before adding a second slot |
| F5-16 | Info | WebView2 browser shortcuts (F5, Ctrl+P, Ctrl+F) cannot be disabled in this Tauri version | Accepted; reload is now safe |

Also fixed during P5 (outside the review): the reload/unlocked-session bug (§3.4) and the Argon2 compatibility gap (§3.1, §5).

Verified sound: `OsRng` key/salt/nonce generation; `Zeroizing` keys; fresh nonces; versioned length-prefixed AAD; no plaintext on authentication failure; parameterised SQL; consistent lock order; strict production CSP; command access control; clipboard secret flags; unbiased generator; release build settings; no secret logging.

### 9.4 Windows installer

- Build: `npm run tauri build` (bundle targets "all").
- Outputs in `src-tauri/target/release/bundle/`: `msi/password-manager_0.1.0_x64_en-US.msi` (3.2 MB) and `nsis/password-manager_0.1.0_x64-setup.exe` (2.31 MB).
- MSI contents: only `password-manager.exe` (6.7 MB); no source, `dist`, `.pdb`, or backup files.
- **MSI installed and tested** with a throwaway vault: launch, first-run creation with the 12-character rule, lock/unlock, credential CRUD, generator, backup/restore, password change, auto-lock, clipboard, restart and persistence, F5 reload, devtools disabled, link drag blocked, data in `%APPDATA%\com.omarr.passwordmanager`. All passed.
- The installed app created schema version 1 with a 64 MiB/t=3/p=1 key record; WebView2 autofill tables were empty after use.
- Uninstall removed the program and its uninstall entry and left app data in place.

Limitations:

- Tested only on the development machine (Windows 11 Home has no Sandbox); a clean-machine install is unverified.
- The NSIS installer was built but not installed.
- Installers are not code-signed.

## 10. Known limitations and threat model

- While unlocked, plaintext must exist in process memory to display/use credentials.
- Same-user malware, keyloggers, screen capture, or a compromised OS can capture secrets; this app does not defend against a compromised endpoint.
- Clipboard clearing is best effort (F5-06).
- Auto-lock is enforced by the frontend only and does not trigger on Windows sleep or session lock (F5-05).
- Zeroization reduces some secret lifetimes but cannot guarantee erasure of every copy.
- A forgotten master password means the vault and its backups are unrecoverable.
- Changing the master password does not protect old backups or restore recovery copies made under the previous password (F5-02).
- Timestamps and row existence are not authenticated (F5-11).
- v1 backups made before commit `c63d5cb` cannot be restored.
- An unsupported (newer) database version stops the app from launching without an explanatory message.
- Installers are unsigned and untested on a clean machine.
- Until an independent security review is complete and its findings addressed, retain another trusted password manager as the primary store.

## 11. Working conventions

- Work in small, related steps and verify at meaningful milestones rather than after every tiny edit.
- Explain important code and add short comments for non-obvious behavior.
- Propose code changes and get approval before editing; never remove or rewrite code silently, even temporarily.
- Do not add libraries or make broad structural changes without a clear reason and discussion.
- Do not change cryptographic parameters without benchmark results and a compatibility plan; never remove a supported Argon2 setting that existing data may use.
- Schema changes go through numbered migrations (§4.2).
- Use direct Windows PowerShell and VS Code instructions.
- Do not claim a feature is complete until it has been tested.
- Keep commit messages short (subject plus at most a brief body).
- Update this file as the single source of truth whenever implementation, priority, or architecture changes.
