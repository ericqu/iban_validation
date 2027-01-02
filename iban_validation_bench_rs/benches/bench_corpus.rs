//! Correctness, then speed, of the same libraries as `bench_ibv_rs`, on the many IBANs of
//! `conformance/corpus.csv` instead of a single German one.
//!
//! ```sh
//! cargo bench -p iban_validation_bench_rs --bench bench_corpus
//! ```

use criterion::{BenchmarkId, Criterion, Throughput, criterion_group, criterion_main};
use std::collections::BTreeMap;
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
