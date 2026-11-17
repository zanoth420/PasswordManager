//! Tauri IPC commands exposed to the webview.
//!
//! Each command is a thin wrapper: it acquires the session and database
//! locks (always session first, then database) and delegates to the
//! domain modules. Command names are the function names, so moving them
//! between modules does not change what the frontend invokes.

pub mod backup;
pub mod credentials;
pub mod generator;
pub mod vault;
