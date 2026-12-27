//! Checks the generated country tables against the files they come from.
//!
//! The other tests, and the fuzzer, compare functions that all read those tables, so
//! they cannot see a wrong entry in them. The structures are parsed again here on purpose, without
//! any code or data of the crate or of `pre_process_registry.py`.
use iban_validation_rs::{CountrySet, ValidationError, get_source_file, validate_iban_str_with};
use std::collections::BTreeMap;

/// What the source file says about one country code.
struct Entry {
    /// Class (`n`, `a` or `c`) of each BBAN position.
    classes: String,
    example_bban: String,
}

impl Entry {
    fn new(country: &str, structure: &str, example: &str) -> Self {
        assert_eq!(&structure[..2], country);
        assert_eq!(&example[..2], country);
        let classes = bban_classes(structure);
        assert_eq!(classes.len(), example.len() - 4, "{country}");
        Entry {
            classes,
            example_bban: example[4..].to_string(),
        }
    }
}

fn read_source(name: &str) -> String {
    let path = format!(
        "{}/../iban_validation_preprocess/{name}",
        env!("CARGO_MANIFEST_DIR")
    );
    std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{path}: {e}"))
}

/// The cells of a registry row, one per country, without the row name.
fn row<'a>(registry: &'a str, name: &str) -> Vec<&'a str> {
    registry
        .lines()
        .find_map(|line| line.strip_prefix(name)?.strip_prefix('\t'))
        .unwrap_or_else(|| panic!("no row {name:?} in the registry"))
        .split('\t')
        .map(|cell| cell.trim_matches(['"', ' ']))
        .collect()
}

/// "DE2!n8!n10!n" -> "nnnnnnnnnnnnnnnnnn", the country code and check digits left out.
fn bban_classes(structure: &str) -> String {
    let mut rest = structure[2..].strip_prefix("2!n").unwrap();
    let mut classes = String::new();
    while let Some((count, tail)) = rest.split_once('!') {
        let (class, tail) = tail.split_at(1);
        assert!(matches!(class, "n" | "a" | "c"), "{structure}");
        classes += &class.repeat(count.parse().unwrap());
        rest = tail;
    }
    assert!(rest.is_empty(), "{structure}");
    classes
}

/// Every country code of the registry, territories included.
fn registry_entries() -> BTreeMap<String, Entry> {
    // The file the table says it was generated from: nothing to update here for a new
    // registry version, and an error if the table was not regenerated.
    let registry = read_source(get_source_file());

    let codes = row(&registry, "IBAN prefix country code (ISO 3166)");
    let territories = row(
        &registry,
        "Country code includes other countries/territories",
    );
    let structures = row(&registry, "IBAN structure");
    let examples = row(&registry, "IBAN electronic format example");
    assert!(codes.len() > 80, "only {} countries", codes.len());
    assert_eq!(codes.len(), territories.len());
    assert_eq!(codes.len(), structures.len());
    assert_eq!(codes.len(), examples.len());

    let mut entries = BTreeMap::new();
    for (i, &country) in codes.iter().enumerate() {
        // "GF, MF (French part)" or "N/A"; a territory has the structure of its country.
        let territories = territories[i].split(',').filter(|&cell| cell != "N/A");
        for code in std::iter::once(country).chain(territories.map(|cell| &cell.trim()[..2])) {
            let entry = Entry::new(country, structures[i], examples[i]);
            let previous = entries.insert(code.to_string(), entry);
            assert!(previous.is_none(), "{code} is in the registry twice");
        }
    }
    entries
}

/// The countries of the opt-in `non_registry` feature.
#[cfg(feature = "non_registry")]
fn non_registry_entries() -> BTreeMap<String, Entry> {
    let csv = read_source("iban_registry_non_registry.csv");
    let mut lines = csv.lines();
    let header: Vec<&str> = lines.next().unwrap().split(',').collect();
    let column = |name| header.iter().position(|&h| h == name).unwrap();
    let (code, structure, example) = (
        column("country_code"),
        column("iban_structure"),
        column("example_iban"),
    );

    let mut entries = BTreeMap::new();
    for line in lines {
        let cells: Vec<&str> = line.split(',').collect();
        // No cell is quoted today; a comma inside one would shift the columns.
        assert_eq!(cells.len(), header.len(), "{line}");
        let entry = Entry::new(cells[code], cells[structure], cells[example]);
        let previous = entries.insert(cells[code].to_string(), entry);
        assert!(previous.is_none(), "{} is in the file twice", cells[code]);
    }
    assert!(!entries.is_empty());
    entries
}

fn mod97(s: &str) -> u32 {
    s.chars().fold(0, |acc, c| {
        let value = c.to_digit(36).unwrap();
        (acc * if value < 10 { 10 } else { 100 } + value) % 97
    })
}

/// Tries every letter and digit at every BBAN position of every country code.
fn assert_positions_follow(entries: &BTreeMap<String, Entry>, set: CountrySet) {
    for (code, entry) in entries {
        for (i, class) in entry.classes.chars().enumerate() {
            for c in ('0'..='9').chain('A'..='Z').chain('a'..='z') {
                let mut bban = entry.example_bban.clone();
                bban.replace_range(i..=i, c.encode_utf8(&mut [0; 4]));
                // The check digits are correct, so only the class can reject the IBAN.
                let check = 98 - mod97(&format!("{bban}{code}00"));
                let iban = format!("{code}{check:02}{bban}");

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

fn assert_accepted_codes(entries: &BTreeMap<String, Entry>, set: CountrySet) {
    for first in 'A'..='Z' {
        for second in 'A'..='Z' {
            let code = format!("{first}{second}");
            let known = validate_iban_str_with(&code, set) != Err(ValidationError::InvalidCountry);
            assert_eq!(known, entries.contains_key(&code), "{code}");
        }
    }
}

#[test]
fn registry_table_follows_its_source() {
    let entries = registry_entries();
    assert_positions_follow(&entries, CountrySet::Registry);
    assert_accepted_codes(&entries, CountrySet::Registry);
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
    assert_accepted_codes(&entries, CountrySet::WithNonRegistry);
}
