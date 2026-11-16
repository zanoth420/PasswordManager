fn main() {
    tauri_build::try_build(tauri_build::Attributes::new().app_manifest(
        tauri_build::AppManifest::new().commands(&[
            "create_vault",
            "get_existing_vault",
            "unlock_vault",
            "lock_vault",
            "change_master_password",
            "create_credential",
            "list_credentials",
            "get_credential",
            "update_credential",
            "delete_credential",
            "create_backup",
            "restore_backup",
            "generate_password",
        ]),
    ))
    .expect("failed to run tauri-build");
}
