#![no_main]

//! Every `extern "C"` entry point of iban_validation_c, called from Rust with
//! exact-size buffers so AddressSanitizer catches any out-of-bounds read.
//! See `check_c_ffi` in `src/lib.rs` for the invariants.

use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    iban_validation_rs_fuzz::check_c_ffi(data);
});
