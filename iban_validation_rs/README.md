# Iban Validation rs
Facilitate validation of ibans and getting the bank identifier and branch identifier in Rust.

```sh
cargo add iban_validation_rs
```

```rust
use iban_validation_rs::{validate_iban_str, validate_iban_str_print, Iban, ValidationError};

// Just a yes/no answer, with the reason when it is no:
assert!(validate_iban_str("DE44500105175407324931").is_ok());
assert_eq!(validate_iban_str("FR1234"), Err(ValidationError::InvalidSizeForCountry));

// Or validate once and read the identifiers:
let iban = Iban::new("AL47212110090000000235698741").unwrap();
assert_eq!(iban.bank_id(), Some("212"));
assert_eq!(iban.branch_id(), Some("11009"));

// Print format, where spaces are ignored:
assert!(validate_iban_str_print("DE44 5001 0517 5407 3249 31").is_ok());
```

`Iban` borrows its input rather than copying it. See the [documentation](https://docs.rs/iban_validation_rs) for the
complete API.

## Design Goals

This project is designed as a **validation engine**, not a user-facing IBAN formatting or parsing library.

The primary goals are:

- **Fast validation** of IBANs, reading the input at most twice
- **Zero or minimal allocation** during validation
- **Deterministic performance** with explicit input limits
- **Accurate, country-specific structure validation** based on the official IBAN registry
- **Low dependency footprint** to ease integration in larger systems and FFI contexts

These goals intentionally favor backend and batch-processing use cases over convenience-oriented APIs.

## Validation Modes

The library provides **two distinct validation paths**, each with different trade-offs. Both are case-sensitive: the
country code must be in uppercase (`de44...` is rejected), and lowercase letters are accepted only where the structure of
the country allows them.

### Electronic (Strict) IBAN Validation

This mode expects an IBAN in *electronic format* (no spaces, no separators).

Characteristics:
- Known length upfront
- Early rejection on incorrect length
- Tight inner loop with minimal branching
- Highest possible performance
- Fastest when the positions that accept both digits and letters hold digits, as in most IBANs; a letter there needs a
  second pass

This mode is recommended for:
- Backend systems
- Batch validation
- Data pipelines
- Situations where the IBAN is already normalized

### Print / User-Friendly IBAN Validation

This mode accepts IBANs in *print format*, where spaces may appear between characters.

Characteristics:
- Streaming validation with space filtering
- Single-pass processing without allocation
- Explicit input length limit for safety: at most 65 bytes, spaces included
- Slightly lower performance due to mandatory per-byte inspection

Because spaces must be inspected and skipped, this mode is **inherently slower** than strict validation. This cost is fundamental and not an implementation artifact.

Both modes accept the same IBANs, but for an invalid input they can report a different error. Strict validation
checks the length first; the print mode only knows it at the end of its single pass, so it may find another problem
earlier. Use the error to explain a rejection, not to compare the two modes:

| Input | Strict | Print |
| --- | --- | --- |
| `""` | `MissingCountry` | `InvalidSizeForCountry` |
| `"XX00"` | `InvalidCountry` | `InvalidChecksum` |
| `"DE445001051754073249?"` (one short, and a bad character) | `InvalidSizeForCountry` | `StructureIncorrectForCountry` |

This mode is intended for:
- Ingesting user-provided data
- Transitional systems where normalization is not guaranteed


## Use Cases
The package is **not a general-purpose IBAN parsing or formatting library**. It is intentionally **not user-facing** and is designed primarily for backend systems.
Both the input and output of the library are intended to be in the 'electronic' format; the print format is accepted as input only by the dedicated functions (see [Validation Modes](#validation-modes)).

The BBAN (Basic Bank Account Number, what follows the country code and the check digits) is validated against the structure the registry gives for the country: its length, and the type of character (digit, uppercase letter, or alphanumeric) at every position. The bank and branch identifiers are then read from their registry positions. Checks beyond that structure are intentionally out of scope: national check digits inside the BBAN are not verified, nor whether the bank or branch exists.

The country structures are generated from the official IBAN registry by a Python script, so a new version of the registry needs little or no change to the library code.

## Performance Philosophy

This project treats performance characteristics as part of the public contract.

In particular:
- Validation time is proportional to the number of bytes inspected
- Input normalization (such as space removal) is avoided where possible
- When normalization is required, its cost is explicit and documented
- Benchmarks are included to detect performance regressions over time

As a result, the library may appear lower-level than typical IBAN validation utilities, but it provides predictable behavior suitable for high-throughput systems.

## Errors

Whether an IBAN is valid is stable. For an invalid IBAN, the error is one of its actual problems. If there are several,
which one is reported is unspecified and may change between functions or versions. `ModuloIncorrect` is reported only when
the country, length and characters are all correct.

## Non-registry countries

Off by default, opt in with the `non_registry` Cargo feature:

```toml
iban_validation_rs = { version = "...", features = ["non_registry"] }
```

When enabled, 22 additional countries become available for validation: IBAN-shaped
account numbers that are **not** published in the official SWIFT IBAN registry:
AO, BF, BJ, CF, CG, CI, CM, CV, DZ, GA, GQ, GW, IR, KM, MA, MG, ML, MZ, NE, SN,
TD, TG.

This data is community-sourced (from the `schwifty` Python library's
`overwrite.json`), not SWIFT-registered, so their structure specs carry weaker
correctness guarantees than the default, registry-backed country set. With the
feature off, the accepted country set and generated registry code are
byte-for-byte identical to a build without this feature.

Compiling in the feature does **not** change default behavior: `validate_iban_str`,
`validate_iban_str_print`, and `Iban::new` remain registry-only. Accepting the
non-registry countries is always an explicit, per-call runtime choice, made with
the `CountrySet` enum and the corresponding `_with` functions:

```rust
use iban_validation_rs::{validate_iban_str_with, CountrySet};

// Registry-only (same as validate_iban_str):
validate_iban_str_with("AO49012345678901234567890", CountrySet::Registry); // Err(InvalidCountry)

// Opt in to the non-registry country set:
validate_iban_str_with("AO49012345678901234567890", CountrySet::WithNonRegistry); // Ok(true)
```

`is_non_registry_country(cc)` reports whether a two-letter country code is one of
the non-registry countries (always `false` when the feature is off), and
`NON_REGISTRY_COUNTRIES` (available only with the feature on) lists them.

# Changes
 - 0.1.34: faster validation in electronic format, same results and same errors: an IBAN is now checked with one weighted sum instead of one table lookup per character, most IBANs take 4 to 5 times less time (measured on x86-64 and Apple M4). An IBAN with a letter where its country accepts both digits and letters takes about the same time as before, and one with a character that is not accepted up to 10% more. The print format functions are unchanged. On WebAssembly this needs the `simd128` target feature; without it, nothing changes.
 - 0.1.33: added `validate_iban_bytes_with` and `validate_iban_bytes_print_with`, which take bytes that need not be UTF-8, `REGISTRY_VERSION`, and `Iban::bank_id()` and `Iban::branch_id()`. `ValidationError` is now `Clone`, `Eq` and `Hash`, and the result of `Iban::get_iban` can outlive the `Iban`. Deprecated `ValidationError::TooShort`, which is never returned, the `*_pos_*` fields of `IbanFields` (use `bank_id_range()` and `branch_id_range()`), and the `iban_bank_id` and `iban_branch_id` fields of `Iban` (use `bank_id()` and `branch_id()`). An input whose first two characters include a non-ASCII one, such as `€`, is now reported as `InvalidCountry` instead of `MissingCountry`. Documented what an error means when an IBAN has several problems. Corrected what is checked in the BBAN (the length and the type of character at every position, not only the length), and the documentation of `Iban`, which borrows its input instead of owning a copy. Added an example, the length limit of the print format and the documentation of `Iban::new` and `validate_iban_with_data`.
 - 0.1.32: corrected the message of `ValidationError::InvalidSizeForCountry` (it said the length "does match"). Documented why strict and print validation can report different errors. Added `IbanFields::bank_id_range` / `branch_id_range` (where an identifier is in the IBAN), `Iban::country_code` and `Iban::is_non_registry`. Faster validation: characters are checked with a lookup table instead of one function call each (about 1.3 to 1.9 times faster on valid IBANs). As a consequence `validate_iban_str_print` now reports most IBANs of the wrong length as `InvalidSizeForCountry`, like `validate_iban_str`, instead of `StructureIncorrectForCountry`.
 - 0.1.31: added the Åland Islands (`AX`), which the registry lists under Finland and which were wrongly rejected; territories are now read from the registry file instead of a hardcoded list. added fuzzing of the public API. `ValidationError::TooShort` is never returned; it will be deprecated and changed in a future release. rust updated to 1.100.1.
 - 0.1.30: updated to registry version 103 (a change to Brazil IBAN definition). rust updated to 1.99.0.
 - 0.1.29: `non_registry` countries are now a runtime opt-in (`CountrySet`, `validate_iban_str_with`, `validate_iban_str_print_with`, `Iban::new_with`) rather than folded into the default lookup whenever the feature is compiled in; added `is_non_registry_country` and `NON_REGISTRY_COUNTRIES`. Upgrade to polars 0.55.2 and rust 1.98.1.
 - 0.1.28: upgraded to polars 0.54.4, rust 1.96.1, update to iban registry version 102 from Jun 2026 (no significant changes for this package)
 - 0.1.27: upgraded to polars 0.53.0, rust 1.93.1
 - 0.1.26: added user_friendly iban validation (handle spaces), added compile time checks, and updated to rust 1.93, dropping python 3.9, adding python 3.14
 - 0.1.25: added forbidden checksums in the validation
 - 0.1.23: upgraded to latest Iban register (version 101), only change Portugal (no branch anymore). updated to rust 1.92.0.
 - 0.1.22: upgraded to latest Iban register (version 100), only Albania (AL) and Poland (PL) have changes affecting this project. updated to rust 1.91.1.
 - 0.1.21: upgraded to polars 0.52.0, rust 1.91, improved internal data structure. Enable modern CPU instruction on x86 (x86-64-v3) and Mac (M1) for python, polars and c packages.
 - 0.1.20: technical update upgraded to polars 0.51.0, rust 1.90
 - 0.1.19: technical update upgraded to polars 0.50.0, rust 1.89 
 - 0.1.18: technical update upgraded to polars 0.49.1, pyo3 0.25, rust 1.88
 - 0.1.17: memory usage reduced.
 - 0.1.16: improved performance, added territories for GB and FR, and more tests, added WASM (experimental for now), added fuzzer.
 - 0.1.15: improved performance (char to bytes) and improved c wrapper doc.
 - 0.1.14: fixed error for country code IQ (using pdf instead of technical input file).
 - 0.1.11: eliminated rust dependecies (rust code generated from Python instead of Hash and Serde).
 - 0.1.9: improve mod97 perf (reduce memory needed).
 - 0.1.8: improve mod97 perf (cpu memory tradeoff).
 - 0.1.7: improve performance related to the Iban structure again.
 - 0.1.6: improve performance related to the Iban structure.
 - 0.1.5: improved documentation.
 - 0.1.4: technical update; updated polars dependency to polars 0.46.0, and py03 0.23 impacting only the Python packages.
 - 0.1.3: Updated to latest [Iban Register](https://www.swift.com/standards/data-standards/iban-international-bank-account-number) v99 from Dec 2024.