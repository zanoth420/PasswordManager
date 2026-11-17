//! Restricts webview navigation to the application's own pages.
//!
//! Tauri allows navigation to any URL by default, and CSP does not cover
//! top-level navigation. Without this guard, injected script could send
//! data out by navigating to an attacker's URL. Remote pages cannot call
//! the app's commands, but they must not be loaded at all.

use tauri::plugin::{Builder, TauriPlugin};
use tauri::{Runtime, Url};

// Vite dev server from tauri.conf.json `devUrl`; allowed in debug builds only.
const DEV_SERVER_PORT: u16 = 1420;

/// Whether the main webview may navigate to this URL.
pub fn is_allowed_navigation(url: &Url) -> bool {
    let host = url.host_str();

    match url.scheme() {
        // Tauri's bundled-asset origins (custom protocol on macOS/Linux,
        // http(s)://tauri.localhost on Windows).
        "tauri" => host == Some("localhost"),
        "http" | "https" if host == Some("tauri.localhost") => true,
        "http" => {
            cfg!(debug_assertions)
                && host == Some("localhost")
                && url.port() == Some(DEV_SERVER_PORT)
        }
        _ => false,
    }
}

/// A plugin that blocks every navigation outside the application.
pub fn guard<R: Runtime>() -> TauriPlugin<R> {
    Builder::new("navigation-guard")
        .on_navigation(|_webview, url| is_allowed_navigation(url))
        .build()
}
