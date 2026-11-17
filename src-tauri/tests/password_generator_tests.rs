use password_manager_lib::password_generator::generate_password;

// The generator's character sets, as documented in password_generator.rs.
const LOWERCASE: &str = "abcdefghijklmnopqrstuvwxyz";
const UPPERCASE: &str = "ABCDEFGHIJKLMNOPQRSTUVWXYZ";
const NUMBERS: &str = "0123456789";
const SYMBOLS: &str = "!@#$%^&*()-_=+[]{};:,.?";
const AMBIGUOUS: &str = "lO01";

// Returns the four category sets, with ambiguous characters removed if requested.
fn category_sets(exclude_ambiguous: bool) -> [String; 4] {
    let strip = |set: &str| -> String {
        set.chars()
            .filter(|c| !(exclude_ambiguous && AMBIGUOUS.contains(*c)))
            .collect()
    };

    [
        strip(LOWERCASE),
        strip(UPPERCASE),
        strip(NUMBERS),
        SYMBOLS.to_string(),
    ]
}

fn generate(length: usize, categories: [bool; 4], exclude_ambiguous: bool) -> String {
    generate_password(
        length,
        categories[0],
        categories[1],
        categories[2],
        categories[3],
        exclude_ambiguous,
    )
    .unwrap()
}

const ALL: [bool; 4] = [true, true, true, true];

#[test]
fn all_supported_lengths_produce_exact_length() {
    for length in 8..=64 {
        assert_eq!(generate(length, ALL, false).len(), length);
        assert_eq!(generate(length, ALL, true).len(), length);
    }
}

#[test]
fn out_of_range_lengths_are_rejected() {
    for length in [0, 1, 7, 65, 1_000, usize::MAX] {
        assert!(
            generate_password(length, true, true, true, true, false).is_err(),
            "length {length} should be rejected"
        );
    }
}

#[test]
fn no_character_category_is_rejected() {
    for exclude_ambiguous in [false, true] {
        assert!(generate_password(16, false, false, false, false, exclude_ambiguous).is_err());
    }
}

#[test]
fn single_category_uses_only_that_category() {
    for exclude_ambiguous in [false, true] {
        let sets = category_sets(exclude_ambiguous);

        for (index, set) in sets.iter().enumerate() {
            let mut categories = [false; 4];
            categories[index] = true;

            for _ in 0..50 {
                let password = generate(32, categories, exclude_ambiguous);

                assert!(
                    password.chars().all(|c| set.contains(c)),
                    "category {index} produced a character outside its set"
                );
            }
        }
    }
}

// Covers every non-empty combination of categories at the minimum length,
// where a missing guarantee would frequently leave a category out.
#[test]
fn every_selected_category_is_always_present() {
    for exclude_ambiguous in [false, true] {
        let sets = category_sets(exclude_ambiguous);

        for mask in 1u8..16 {
            let categories = [mask & 1 != 0, mask & 2 != 0, mask & 4 != 0, mask & 8 != 0];

            for _ in 0..100 {
                let password = generate(8, categories, exclude_ambiguous);

                for (index, set) in sets.iter().enumerate() {
                    let present = password.chars().any(|c| set.contains(c));

                    assert_eq!(
                        present, categories[index],
                        "category {index} presence mismatch for mask {mask:04b}"
                    );
                }
            }
        }
    }
}

#[test]
fn ambiguous_characters_are_excluded_only_when_requested() {
    let mut seen_ambiguous_without_exclusion = false;

    for _ in 0..200 {
        let excluded = generate(64, ALL, true);
        assert!(!excluded.chars().any(|c| AMBIGUOUS.contains(c)));

        let included = generate(64, ALL, false);
        seen_ambiguous_without_exclusion |= included.chars().any(|c| AMBIGUOUS.contains(c));
    }

    // Without exclusion, the full character set must be reachable.
    assert!(seen_ambiguous_without_exclusion);
}

#[test]
fn ambiguous_exclusion_with_numbers_only_uses_remaining_digits() {
    for _ in 0..50 {
        let password = generate(64, [false, false, true, false], true);

        assert!(password.chars().all(|c| "23456789".contains(c)));
    }
}

#[test]
fn output_is_ascii_and_within_selected_characters() {
    for exclude_ambiguous in [false, true] {
        let allowed: String = category_sets(exclude_ambiguous).concat();

        for _ in 0..50 {
            let password = generate(64, ALL, exclude_ambiguous);

            assert!(password.is_ascii());
            assert!(password.chars().all(|c| allowed.contains(c)));
        }
    }
}

// A sanity check that output is not constant. The chance of two random
// 64-character passwords colliding is negligible.
#[test]
fn consecutive_passwords_differ() {
    assert_ne!(generate(64, ALL, false), generate(64, ALL, false));
}
