
# Important Commands

Run Rust tests:
```powershell
cargo test --manifest-path src-tauri/Cargo.toml
```

Start the desktop application in development mode:
```powershell
npm run tauri dev
```

Check Rust code for compilation errors:
```powershell
cargo check --manifest-path src-tauri/Cargo.toml
```

######

## One important limitation: secure_delete does not guarantee physical erasure on SSDs or removal from old backups. That's expected and should be documented, not treated as a blocker.

# One known limitation: decrypted credentials are ordinary Rust and JavaScript strings in some paths. Zeroizing protects key buffers and selected temporary buffers, but it cannot guarantee that every plaintext copy is immediately erased. >>This is worth understanding, but it doesn't require redesigning the encryption system.

Two improvements remain:
1. Failed authentication leaves the entered master password in React state until another action clears it.
2. Locking clears application state, but cannot guarantee physical erasure of JavaScript memory.

One additional implementation detail worth addressing eventually: list_credentials decrypts full credential records to create summaries, including passwords and notes that it doesn't return. Those temporary plaintext values aren't explicitly zeroized before being dropped. We should improve that when revisiting credential memory handling.

