//! Replays the fuzz invariants on the stable toolchain, without libFuzzer:
//! - the registry examples and a few non-registry IBANs, plus mutations of them
//!   (print form, lowercase, truncated, extended, one byte changed);
//! - every committed past crash under `fuzz/regressions/<target>/`;
//! - the local fuzzing corpus under `fuzz/corpus/<target>/`, when present.
//!
//! When `make fuzz` finds a crash, copy the file from `fuzz/artifacts/<target>/`
//! to `fuzz/regressions/<target>/` once it is fixed, so it is replayed here forever.

use std::fs;
use std::path::Path;

use iban_validation_rs_fuzz::{check_c_ffi, check_rust_api};

const NON_REGISTRY: &[&str] = &[
    "AO48012345678901234567890",
    "BF23012345678901234567890123",
    "DZ090123456789012345678901",
    "IR850123456789012345678901",
    "MA36012345678901234567890123",
    "SN06AB2345678901234567890123",
];

fn check_all(input: &[u8]) {
    check_rust_api(input);
    check_c_ffi(input);
}

fn seeds() -> Vec<String> {
    let examples = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../iban_validation_rs/data/IBAN Examples.txt"
    );
    let text = fs::read_to_string(examples).expect("IBAN Examples.txt");
    let mut seeds: Vec<String> = text
        .lines()
        .skip(1)
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .map(String::from)
        .collect();
    assert!(seeds.len() > 80, "examples file looks truncated");
    seeds.extend(NON_REGISTRY.iter().map(|s| s.to_string()));
    seeds
}

#[test]
fn seeds_and_mutations() {
    for seed in seeds() {
        let b = seed.as_bytes();
        check_all(b);
        check_all(seed.to_lowercase().as_bytes());
        check_all(format!(" {seed} ").as_bytes());
        check_all(format!("{seed}0").as_bytes());
        check_all(&b[..b.len() - 1]);
        check_all(&[b, b"\0trailing"].concat());
        let spaced: Vec<u8> = b.chunks(4).collect::<Vec<_>>().join(&b' ');
        check_all(&spaced);
        check_all(&b.chunks(4).collect::<Vec<_>>().join(&b'-'));
        for i in 0..b.len() {
            for replacement in [b'0', b'Z', b'a', b' ', b'-', 0, 0xC3] {
                let mut m = b.to_vec();
                m[i] = replacement;
                check_all(&m);
            }
        }
    }
}

#[test]
fn edge_cases() {
    for input in [
        &b""[..],
        b"\0",
        b"D",
        b"DE",
        b"DE00",
        b"\xff\xfe",
        "DE44é00105175407324931".as_bytes(),
        &[b'A'; 200],
        &[b' '; 100],
        &[b'-'; 100],
    ] {
        check_all(input);
    }
}

fn replay_dir(dir: &Path) -> usize {
    let Ok(entries) = fs::read_dir(dir) else {
        return 0;
    };
    let mut n = 0;
    for entry in entries {
        let path = entry.unwrap().path();
        if path.is_file() && !path.file_name().unwrap().to_string_lossy().starts_with('.') {
            let data = fs::read(&path).unwrap();
            let result = std::panic::catch_unwind(|| check_all(&data));
            assert!(result.is_ok(), "replay failed for {}", path.display());
            n += 1;
        }
    }
    n
}

#[test]
fn regressions_and_local_corpus() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut regressions = 0;
    for target in ["rust_api", "c_ffi", "c_harness"] {
        regressions += replay_dir(&root.join("regressions").join(target));
        replay_dir(&root.join("corpus").join(target));
    }
    assert!(regressions >= 2, "committed regression inputs are missing");
}
