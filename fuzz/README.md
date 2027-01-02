# Fuzzing

Coverage-guided fuzzing of the Rust library and of the C API, with
AddressSanitizer. Run everything from the repository root:

```sh
make fuzz                     # every target, 30 s each
make fuzz FUZZ_TIME=900       # longer run (seconds per target)
make fuzz_rust FUZZ_TARGET=c_ffi FUZZ_ARGS="-fork=8"   # one target, 8 processes
make fuzz_c                   # only the C harness
make fuzz_regress             # stable toolchain, no fuzzing: replay seeds + past crashes
make release_check            # make test + make fuzz; run before the all-platform release builds
```

Requirements: `rustup toolchain install nightly` and `cargo install cargo-fuzz`.
The C harness also needs a clang that ships libFuzzer. Apple's clang does not,
so on macOS install Homebrew's (`brew install llvm`); the Makefile picks it up,
or set `FUZZ_CLANG=/path/to/clang`. Its LLVM version should be close to the one
of the nightly toolchain (`rustc +nightly -vV`).

## Targets

| Target | What it exercises |
| --- | --- |
| `rust_api` | `validate_iban_str*`, `validate_iban_str_print*`, `validate_iban_bytes*`, `Iban::new*`, `OwnedIban::new*`, `OwnedIban::from_print*`, `validate_iban_get_numeric*`, both `CountrySet`s |
| `c_ffi` | every `extern "C"` function of `iban_validation_c`, called from Rust with exact-size buffers |
| `c_harness` | [c/fuzz_c_api.c](c/fuzz_c_api.c), the C API through `iban_validation.h`, linked with the ASan-instrumented static library |

The targets check more than "does not crash". The checks live in
[src/lib.rs](src/lib.rs) and compare the entry points against each other:

- strict, print, `Iban`, `OwnedIban`, bytes and numeric APIs agree on validity;
- validity and errors are right according to the registry file, parsed separately: each error is a
  real problem of the input, although two functions may report different ones;
- strict and print agree on `ModuloIncorrect`, which is only reported when nothing else is wrong;
- the print form gives the same answer as the strict form with its spaces removed, and its dashes when they are accepted;
- bank/branch offsets (C) and slices (Rust) describe the same identifiers;
- the non-registry set is a superset that only adds the non-registry countries;
- C result structs are always fully written, and views point inside the input.

ASan reports out-of-bounds reads in the crate's own code. Reads that happen
inside the precompiled `std` (for example `str::from_utf8`) are not
instrumented, and the cross-checks above are what catch those.

## When a crash is found

libFuzzer writes the input to `fuzz/artifacts/<target>/` (ignored by git).

1. Reproduce it: `cargo +nightly fuzz run <target> fuzz/artifacts/<target>/crash-...`
   (for the C harness: `target/fuzz_c/c_harness <file>`).
2. Fix the bug.
3. Move the file to `fuzz/regressions/<target>/` and commit it. `make test` replays
   that directory on stable through [tests/replay.rs](tests/replay.rs).

`fuzz/corpus/` is local and ignored. `make fuzz_seed` fills it with the registry
examples, and `make fuzz_cmin` shrinks it once it grows.
