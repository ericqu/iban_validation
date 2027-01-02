//! Correctness, then speed, of the same libraries as `bench_ibv_rs`, on the many IBANs of
//! `conformance/corpus.csv` instead of a single German one.
//!
//! ```sh
//! cargo bench -p iban_validation_bench_rs --bench bench_corpus
//! ```
//!
//! `make correctness_table` only writes the table of wrong answers in the README.

use criterion::{BenchmarkId, Criterion, Throughput, criterion_group, criterion_main};
use std::collections::{BTreeMap, BTreeSet};
use std::env;
use std::fs;
use std::hint::black_box;
use std::panic;
use std::path::Path;
use std::str::FromStr;
use std::time::Duration;

/// IBANs per workload. Every library gets the same ones, in the same order.
const SAMPLE: usize = 2_000;

type Validate = fn(&str) -> bool;

const LIBRARIES: &[(&str, Validate)] = &[
    ("iban_validation_rs", |s| {
        iban_validation_rs::validate_iban_get_numeric(s).is_ok()
    }),
    ("iban_validation_rs_type", |s| {
        iban_validation_rs::Iban::new(s).is_ok()
    }),
    ("iban_validation_rs_owned", |s| {
        iban_validation_rs::OwnedIban::new(s).is_ok()
    }),
    ("iban_check", |s| iban_check::validate(s).is_ok()),
    ("iban_validate", |s| {
        iban_validate::Iban::from_str(s).is_ok()
    }),
    ("iban_short", |s| iban_short::Iban::from_str(s).is_ok()),
    ("use_iban", |s| use_iban::Iban::from_str(s).is_ok()),
    ("iban_parser", |s| iban_parser::parse_iban(s).is_valid),
    ("schwifty", |s| schwifty::validate(s).is_ok()),
];

struct Row {
    kind: String,
    country: String,
    iban: String,
    expected: String,
}

fn corpus() -> Vec<Row> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../conformance/corpus.csv");
    let text = fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    text.lines()
        .skip(1)
        .map(|line| {
            let mut fields = line.split(',').map(str::to_owned);
            let mut next = || fields.next().expect("a field is missing");
            Row {
                kind: next(),
                country: next(),
                iban: next(),
                expected: next(),
            }
        })
        .collect()
}

/// The crates in the table of the README: name in [`LIBRARIES`], and name on crates.io. This crate
/// is there once: `check_correctness` has already failed if any of its functions is wrong.
const CRATES: &[(&str, &str)] = &[
    ("iban_validation_rs", "iban_validation_rs"),
    ("iban_check", "iban-check"),
    ("iban_validate", "iban_validate"),
    ("iban_short", "iban"),
    ("schwifty", "schwifty"),
    ("use_iban", "use-iban"),
    ("iban_parser", "iban_parser"),
];

/// Columns of the table for the invalid IBANs that a crate accepts, with the kinds of the corpus
/// they count.
const ACCEPTED: &[(&str, &[&str])] = &[
    (
        "Wrong character accepted",
        &[
            "letter where only a digit is allowed",
            "digit where only a letter is allowed",
            "symbol",
            "non-ASCII digit",
        ],
    ),
    (
        "Wrong length, country or check digits accepted",
        &[
            "one character short",
            "one character long",
            "country without IBAN",
            "wrong check digits",
        ],
    ),
    (
        "Lowercase accepted where not allowed",
        &["lower case where not allowed"],
    ),
    (
        "Check digits 00, 01 or 99 accepted",
        &["forbidden check digits"],
    ),
];

/// Version of a crate in `Cargo.lock`: the one that is tested.
fn locked_version(package: &str) -> String {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../Cargo.lock");
    let lock = fs::read_to_string(path).unwrap().replace('\r', "");
    let (_, after) = lock
        .split_once(&format!("name = \"{package}\"\nversion = \""))
        .unwrap_or_else(|| panic!("{package} is not in Cargo.lock"));
    after.split('"').next().unwrap().to_owned()
}

/// The wrong answers of each crate, in Markdown. Each of them is in exactly one column.
fn correctness_table(corpus: &[Row]) -> String {
    let scored: Vec<&Row> = corpus.iter().filter(|r| r.expected != "disputed").collect();
    let valid = scored.iter().filter(|r| r.expected == "valid").count();
    let titles: Vec<&str> = ACCEPTED.iter().map(|(title, _)| *title).collect();
    let mut table = format!(
        "Wrong answers on {} IBANs ({valid} valid, {} invalid), from registry version {}:\n\n\
         | Crate | Wrong answers | Valid IBAN refused | {} | Panic |\n| --- |{}\n",
        scored.len(),
        scored.len() - valid,
        iban_validation_rs::REGISTRY_VERSION,
        titles.join(" | "),
        " ---: |".repeat(titles.len() + 3),
    );

    let hook = panic::take_hook();
    panic::set_hook(Box::new(|_| {}));
    for (name, package) in CRATES {
        let (_, validate) = LIBRARIES.iter().find(|(n, _)| n == name).unwrap();
        let (mut refused, mut panics) = (0, 0);
        let mut countries = BTreeSet::new();
        let mut accepted = vec![0; ACCEPTED.len()];
        for row in &scored {
            match panic::catch_unwind(|| validate(&row.iban)) {
                Err(_) => panics += 1,
                Ok(answer) if answer == (row.expected == "valid") => {}
                Ok(false) => {
                    refused += 1;
                    countries.insert(&row.country);
                }
                Ok(true) => {
                    let kind = row.kind.as_str();
                    let column = ACCEPTED.iter().position(|(_, kinds)| kinds.contains(&kind));
                    accepted[column.expect("a kind of IBAN without a column")] += 1;
                }
            }
        }
        let wrong = refused + panics + accepted.iter().sum::<usize>();
        let refused = match countries.len() {
            0 => refused.to_string(),
            1 => format!("{refused} (1 country)"),
            n => format!("{refused} ({n} countries)"),
        };
        let accepted: Vec<String> = accepted.iter().map(usize::to_string).collect();
        table += &format!(
            "| [{package}](https://crates.io/crates/{package}) {} | {wrong} | {refused} | {} | {panics} |\n",
            locked_version(package),
            accepted.join(" | "),
        );
    }
    panic::set_hook(hook);
    table
}

/// Puts the table between the markers of the README.
fn update_readme(table: &str) {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("README.md");
    let readme = fs::read_to_string(&path).unwrap();
    let (start, end) = ("<!-- correctness:start -->\n", "<!-- correctness:end -->");
    let (before, rest) = readme.split_once(start).expect("no start marker");
    let (_, after) = rest.split_once(end).expect("no end marker");
    fs::write(&path, format!("{before}{start}{table}{end}{after}")).unwrap();
    println!("Table written in {}", path.display());
}

/// Prints the wrong answers of every library, and fails if this one has any: its speed means
/// nothing if it is wrong.
fn check_correctness(corpus: &[Row]) {
    println!("Wrong answers on the conformance corpus (territory prefixes are not scored):");
    let hook = panic::take_hook();
    panic::set_hook(Box::new(|_| {}));
    let mut own_errors = 0;
    for (name, validate) in LIBRARIES {
        let (mut wrong, mut panics) = (0, 0);
        let mut kinds: BTreeMap<&str, usize> = BTreeMap::new();
        let mut rejected: BTreeMap<&str, usize> = BTreeMap::new();
        for row in corpus.iter().filter(|row| row.expected != "disputed") {
            let valid = row.expected == "valid";
            let answer = panic::catch_unwind(|| validate(&row.iban));
            panics += usize::from(answer.is_err());
            if !matches!(answer, Ok(a) if a == valid) {
                wrong += 1;
                *kinds.entry(&row.kind).or_default() += 1;
                if valid {
                    *rejected.entry(&row.country).or_default() += 1;
                }
            }
        }
        println!("  {name}: {wrong} wrong, {panics} panics");
        for (kind, count) in kinds {
            println!("      {kind}: {count}");
        }
        if !rejected.is_empty() {
            let countries: Vec<&str> = rejected.into_keys().collect();
            println!("      valid IBANs rejected from: {}", countries.join(" "));
        }
        if name.starts_with("iban_validation_rs") {
            own_errors += wrong;
        }
    }
    panic::set_hook(hook);
    assert_eq!(own_errors, 0, "iban_validation_rs is wrong, see above");
}

/// Whether the library survives these IBANs: some panic on invalid input.
fn can_run(validate: Validate, ibans: &[&str]) -> bool {
    let hook = panic::take_hook();
    panic::set_hook(Box::new(|_| {}));
    let survives = panic::catch_unwind(|| ibans.iter().filter(|s| validate(s)).count()).is_ok();
    panic::set_hook(hook);
    survives
}

/// A fixed pseudo-random sample: the corpus is sorted by country, which would make the branches
/// unrealistically easy to predict.
fn sample(corpus: &[Row], keep: impl Fn(&Row) -> bool) -> Vec<&str> {
    let mut ibans: Vec<&str> = corpus
        .iter()
        .filter(|row| keep(row))
        .map(|row| row.iban.as_str())
        .collect();
    assert!(ibans.len() >= SAMPLE);
    let mut state = 13_616u64;
    for i in (1..ibans.len()).rev() {
        state = state
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        ibans.swap(i, (state >> 33) as usize % (i + 1));
    }
    ibans.truncate(SAMPLE);
    ibans
}

fn corpus_benches(c: &mut Criterion) {
    let corpus = corpus();
    check_correctness(&corpus);
    if env::var_os("UPDATE_README").is_some() {
        update_readme(&correctness_table(&corpus));
    }

    let workloads = [
        // Digits where both digits and letters are allowed, as in most real IBANs.
        (
            "corpus_valid_digits",
            sample(&corpus, |r| r.kind == "valid with digits where possible"),
        ),
        // Random digits and letters there: the slow case for iban_validation_rs.
        (
            "corpus_valid_letters",
            sample(&corpus, |r| r.kind == "random valid"),
        ),
        (
            "corpus_invalid",
            sample(&corpus, |r| r.expected == "invalid"),
        ),
    ];

    for (workload, ibans) in &workloads {
        let mut group = c.benchmark_group(*workload);
        // Time per iteration is for the whole sample; criterion also gives IBANs per second.
        group.throughput(Throughput::Elements(ibans.len() as u64));
        for (name, validate) in LIBRARIES {
            if !can_run(*validate, ibans) {
                println!("{workload}/{name}: skipped, it panics on some of these IBANs");
                continue;
            }
            group.bench_with_input(BenchmarkId::from_parameter(name), ibans, |b, ibans| {
                b.iter(|| ibans.iter().filter(|s| validate(black_box(s))).count())
            });
        }
        group.finish();
    }
}

criterion_group!(
    name = benches;
    config = Criterion::default()
        .sample_size(20)
        .warm_up_time(Duration::from_secs(1))
        .measurement_time(Duration::from_secs(3));
    targets = corpus_benches
);
criterion_main!(benches);
