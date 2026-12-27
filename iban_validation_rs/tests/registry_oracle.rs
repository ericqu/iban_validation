//! Checks the generated country tables against the files they come from.
//!
//! The other tests, and the fuzzer, compare functions that all read those tables, so
//! they cannot see a wrong entry in them. The files are parsed again by [`registry_source`].
use iban_validation_rs::{CountrySet, ValidationError, validate_iban_str_with};
use std::collections::BTreeMap;

mod registry_source;
#[cfg(feature = "non_registry")]
use registry_source::non_registry_entries;
use registry_source::{Entry, registry_entries};

fn mod97(s: &str) -> u32 {
    s.chars().fold(0, |acc, c| {
        let value = c.to_digit(36).unwrap();
        (acc * if value < 10 { 10 } else { 100 } + value) % 97
    })
}

/// The IBAN of this country code with this BBAN, with the correct check digits.
fn iban_of(code: &str, bban: &str) -> String {
    format!("{code}{:02}{bban}", 98 - mod97(&format!("{bban}{code}00")))
}

/// Tries every letter and digit at every BBAN position of every country code.
fn assert_positions_follow(entries: &BTreeMap<String, Entry>, set: CountrySet) {
    for (code, entry) in entries {
        assert_eq!(validate_iban_str_with(&entry.example, set), Ok(true));
        for (i, class) in entry.classes.chars().enumerate() {
            for c in ('0'..='9').chain('A'..='Z').chain('a'..='z') {
                let mut bban = entry.example[4..].to_string();
                bban.replace_range(i..=i, c.encode_utf8(&mut [0; 4]));
                // The check digits are correct, so only the class can reject the IBAN.
                let iban = iban_of(code, &bban);

                let accepted = match class {
                    'n' => c.is_ascii_digit(),
                    'a' => c.is_ascii_uppercase(),
                    _ => true,
                };
                let expected = if accepted {
                    Ok(true)
                } else {
                    Err(ValidationError::StructureIncorrectForCountry)
                };
                assert_eq!(
                    validate_iban_str_with(&iban, set),
                    expected,
                    "{iban}: the source file has '{class}' at BBAN position {}",
                    i + 1
                );
            }
        }
    }
}

/// No other country code is accepted, whichever country's structure is tried. This does not
/// look for `InvalidCountry`: which problem is reported is unspecified when there are several.
fn assert_no_other_code(entries: &BTreeMap<String, Entry>, set: CountrySet) {
    for first in 'A'..='Z' {
        for second in 'A'..='Z' {
            let code = format!("{first}{second}");
            if entries.contains_key(&code) {
                continue;
            }
            for entry in entries.values() {
                let iban = iban_of(&code, &entry.example[4..]);
                assert!(validate_iban_str_with(&iban, set).is_err(), "{iban}");
            }
        }
    }
}

#[test]
fn registry_table_follows_its_source() {
    let entries = registry_entries();
    assert_positions_follow(&entries, CountrySet::Registry);
    assert_no_other_code(&entries, CountrySet::Registry);
}

#[test]
#[cfg(feature = "non_registry")]
fn non_registry_table_follows_its_source() {
    let mut entries = non_registry_entries();
    assert_positions_follow(&entries, CountrySet::WithNonRegistry);

    for (code, entry) in registry_entries() {
        let previous = entries.insert(code.clone(), entry);
        assert!(previous.is_none(), "{code} is now in the registry");
    }
    assert_no_other_code(&entries, CountrySet::WithNonRegistry);
}
