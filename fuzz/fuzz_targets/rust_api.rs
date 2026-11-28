#![no_main]

//! Pure Rust API: strict, print, `Iban`, numeric offsets, both country sets.
//! See `check_rust_api` in `src/lib.rs` for the invariants.

use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    iban_validation_rs_fuzz::check_rust_api(data);
});
