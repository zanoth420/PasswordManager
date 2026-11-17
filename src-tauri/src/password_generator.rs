use rand::distributions::{Distribution, Uniform};
use rand::rngs::OsRng;
use rand::seq::SliceRandom;
use zeroize::Zeroizing;

/// Generates a cryptographically secure password using OS-backed randomness.
///
/// Every selected character category is guaranteed to appear at least once,
/// and the result is shuffled so those guaranteed characters are not in
/// predictable positions.
pub fn generate_password(
    length: usize,
    include_lowercase: bool,
    include_uppercase: bool,
    include_numbers: bool,
    include_symbols: bool,
    exclude_ambiguous: bool,
) -> Result<String, String> {
    if !(8..=64).contains(&length) {
        return Err("Password length must be between 8 and 64.".into());
    }

    let lowercase: &[u8] = if exclude_ambiguous {
        b"abcdefghijkmnopqrstuvwxyz"
    } else {
        b"abcdefghijklmnopqrstuvwxyz"
    };

    let uppercase: &[u8] = if exclude_ambiguous {
        b"ABCDEFGHIJKLMNPQRSTUVWXYZ"
    } else {
        b"ABCDEFGHIJKLMNOPQRSTUVWXYZ"
    };

    let numbers: &[u8] = if exclude_ambiguous {
        b"23456789"
    } else {
        b"0123456789"
    };

    let symbols: &[u8] = b"!@#$%^&*()-_=+[]{};:,.?";

    let mut character_sets: Vec<&[u8]> = Vec::new();

    if include_lowercase {
        character_sets.push(lowercase);
    }

    if include_uppercase {
        character_sets.push(uppercase);
    }

    if include_numbers {
        character_sets.push(numbers);
    }

    if include_symbols {
        character_sets.push(symbols);
    }

    if character_sets.is_empty() {
        return Err("Select at least one character type.".into());
    }

    let all_characters: Vec<u8> = character_sets
        .iter()
        .flat_map(|set| set.iter().copied())
        .collect();

    let mut rng = OsRng;
    let mut password_bytes = Zeroizing::new(Vec::with_capacity(length));

    // Guarantee at least one character from every selected category.
    for character_set in &character_sets {
        let distribution = Uniform::from(0..character_set.len());
        password_bytes.push(character_set[distribution.sample(&mut rng)]);
    }

    // Fill the remaining positions from all enabled character categories.
    let distribution = Uniform::from(0..all_characters.len());

    while password_bytes.len() < length {
        password_bytes.push(all_characters[distribution.sample(&mut rng)]);
    }

    // Randomize the positions so the guaranteed characters aren't predictable.
    password_bytes.shuffle(&mut rng);

    // The selected character sets contain ASCII characters only.
    String::from_utf8(password_bytes.to_vec())
        .map_err(|_| "Unable to generate password.".to_string())
}
