use password_manager_lib::navigation::is_allowed_navigation;
use tauri::Url;

fn allowed(url: &str) -> bool {
    is_allowed_navigation(&Url::parse(url).unwrap())
}

#[test]
fn application_origins_are_allowed() {
    for url in [
        "http://tauri.localhost/",
        "http://tauri.localhost/index.html",
        "https://tauri.localhost/",
        "tauri://localhost/",
    ] {
        assert!(allowed(url), "{url} was blocked");
    }
}

#[test]
fn external_and_unexpected_urls_are_blocked() {
    for url in [
        "https://example.com/?data=secret",
        "http://example.com/",
        // Look-alike hosts must not match.
        "http://tauri.localhost.example.com/",
        "http://evil-tauri.localhost/",
        "https://user@example.com/",
        // Other local origins and ports.
        "http://localhost:8080/",
        "https://localhost:1420/",
        "http://127.0.0.1:1420/",
        // Other schemes.
        "file:///C:/Windows/win.ini",
        "data:text/html,<p>hi</p>",
        "javascript:alert(1)",
        "about:blank",
        "ftp://tauri.localhost/",
        "tauri://example.com/",
    ] {
        assert!(!allowed(url), "{url} was allowed");
    }
}

// The Vite dev server is only reachable in debug builds; release builds
// must never navigate to it.
#[test]
fn dev_server_is_allowed_only_in_debug_builds() {
    assert_eq!(allowed("http://localhost:1420/"), cfg!(debug_assertions));
}
