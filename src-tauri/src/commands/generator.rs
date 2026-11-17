/// Generates a cryptographically secure password.
///
/// The generation logic lives in `crate::password_generator` so it can be
/// tested directly; this command only forwards the frontend's options.
#[tauri::command]
pub fn generate_password(
    length: usize,
    include_lowercase: bool,
    include_uppercase: bool,
    include_numbers: bool,
    include_symbols: bool,
    exclude_ambiguous: bool,
) -> Result<String, String> {
    crate::password_generator::generate_password(
        length,
        include_lowercase,
        include_uppercase,
        include_numbers,
        include_symbols,
        exclude_ambiguous,
    )
}
