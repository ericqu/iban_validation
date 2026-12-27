//! What the registry, and the CSV file of the `non_registry` countries, say about each
//! country. Parsed here on purpose, without any code or data of the crate or of
//! `pre_process_registry.py`, to check them. Also used by the fuzz crate.
use iban_validation_rs::get_source_file;
use std::collections::BTreeMap;

/// What the source file says about one country code.
pub struct Entry {
    /// Class (`n`, `a` or `c`) of each BBAN position.
    pub classes: String,
    /// The IBAN given as example, that of its country for a territory.
    pub example: String,
}

impl Entry {
    fn new(country: &str, structure: &str, example: &str) -> Self {
        assert_eq!(&structure[..2], country);
        assert_eq!(&example[..2], country);
        let classes = bban_classes(structure);
        assert_eq!(classes.len(), example.len() - 4, "{country}");
        Entry {
            classes,
            example: example.to_string(),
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
pub fn registry_entries() -> BTreeMap<String, Entry> {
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
#[allow(dead_code)] // unused without the feature
pub fn non_registry_entries() -> BTreeMap<String, Entry> {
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
