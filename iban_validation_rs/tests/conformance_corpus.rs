//! Checks the library against `conformance/corpus.csv`: IBANs generated from the SWIFT registry
//! PDF, without using this library or its generated table. See `conformance/README.md`.

use iban_validation_rs::{Iban, OwnedIban, validate_iban_str, validate_iban_str_print};
use std::fs;
use std::path::Path;

/// kind, country, iban, expected, bank, branch, then details that are not used here. No field
/// contains a comma or a quote, so there is no need for a CSV parser.
struct Row<'a> {
    kind: &'a str,
    iban: &'a str,
    expected: &'a str,
    bank: &'a str,
    branch: &'a str,
}

fn parse(line: &str) -> Row<'_> {
    let fields: Vec<&str> = line.split(',').collect();
    assert_eq!(fields.len(), 9, "unexpected line: {line}");
    Row {
        kind: fields[0],
        iban: fields[2],
        expected: fields[3],
        bank: fields[4],
        branch: fields[5],
    }
}

#[test]
fn matches_the_conformance_corpus() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../conformance/corpus.csv");
    let corpus = fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    let (mut valid, mut invalid, mut disputed) = (0, 0, 0);

    for line in corpus.lines().skip(1) {
        let row = parse(line);
        // This library accepts the territory prefixes (JE, MQ...), on which sources disagree.
        let accept = match row.expected {
            "valid" => {
                valid += 1;
                true
            }
            "invalid" => {
                invalid += 1;
                false
            }
            "disputed" => {
                disputed += 1;
                true
            }
            other => panic!("unknown expectation {other}"),
        };

        assert_eq!(validate_iban_str(row.iban).is_ok(), accept, "{line}");

        let print: Vec<String> = row
            .iban
            .chars()
            .collect::<Vec<_>>()
            .chunks(4)
            .map(|group| group.iter().collect())
            .collect();
        let print = print.join(" ");
        assert_eq!(validate_iban_str_print(&print).is_ok(), accept, "{print}");

        assert_eq!(OwnedIban::new(row.iban).is_ok(), accept, "{line}");
        assert_eq!(OwnedIban::from_print(&print).is_ok(), accept, "{print}");

        let iban = Iban::new(row.iban);
        assert_eq!(iban.is_ok(), accept, "{line}");
        if row.expected == "valid" {
            let iban = iban.unwrap();
            let kind = row.kind;
            assert_eq!(iban.bank_id().unwrap_or(""), row.bank, "{kind}: {line}");
            assert_eq!(iban.branch_id().unwrap_or(""), row.branch, "{kind}: {line}");
        }
    }

    // A truncated or empty corpus must not pass.
    assert!(
        valid > 10_000 && invalid > 10_000 && disputed > 100,
        "{valid} valid, {invalid} invalid, {disputed} disputed"
    );
}
