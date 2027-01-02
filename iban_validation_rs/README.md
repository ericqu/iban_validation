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

See the [documentation](https://docs.rs/iban_validation_rs) for the complete API.

## `Iban` or `OwnedIban`

Both are a valid IBAN. They differ by who owns the text:

| | `Iban<'a>` | `OwnedIban` |
| --- | --- | --- |
| Text | Borrowed from the input | Its own copy, stored inline: 34 bytes, no heap allocation |
| Use it to | Validate, read the identifiers and move on | Store an IBAN in a struct, return it, send it to another thread, use it as a key |
| Created with | `Iban::new` | `OwnedIban::new`, `.parse()`, `OwnedIban::from_print`, or from an `Iban` |
| Parts | `bank_id()`, `branch_id()`, `country_code()` | The same, `check_digits()` and `bban()` |
| `{}` and `{:#}` | | `DE44500105175407324931` and `DE44 5001 0517 5407 3249 31` |
| `{:?}` | Shows the whole IBAN | Masked: `OwnedIban(DE44...4931)` |

```rust
use iban_validation_rs::{CountrySet, OwnedIban, Separators};

#[derive(Debug)]
struct Payment {
    to: OwnedIban, // always valid, and no lifetime
}

let to: OwnedIban = "DE44 5001 0517 5407 3249 31".parse().unwrap();
let payment = Payment { to };
assert_eq!(payment.to.as_str(), "DE44500105175407324931");
assert_eq!(payment.to.bank_id(), Some("50010517"));
assert_eq!(format!("{:#}", payment.to), "DE44 5001 0517 5407 3249 31");
assert_eq!(format!("{payment:?}"), "Payment { to: OwnedIban(DE44...4931) }");

// Dashes are accepted only when you ask for them:
let dashes = "DE44-5001-0517-5407-3249-31";
assert!(dashes.parse::<OwnedIban>().is_err());
let iban = OwnedIban::from_print_with_separators(
    dashes,
    CountrySet::Registry,
    Separators::SpacesAndDashes,
);
assert_eq!(iban, Ok(to));
```

- To only validate many IBANs, use `validate_iban_str` or `Iban`, which copy nothing. On an Apple M4 Pro, for a German
  IBAN: `Iban::new` takes 5 ns, `OwnedIban::new` 7 ns, and `Iban::new` followed by a copy into a `String` 21 ns.
- To show an IBAN to a person, use `{:#}`: groups of four, separated by spaces. `{}` and `to_string()` have no spaces: this is
  the form to store or send.
- The letters keep their case: two IBANs that differ only by the case of a letter are not equal.
- `as_str()` checks the encoding on each call, as this crate has no unsafe code. Keep its result in a hot loop, or use
  `as_bytes()`.
- `.parse()` and `TryFrom` accept the electronic and the print format, `OwnedIban::new` only the electronic one.
- They accept the registry countries only. For the others, use `OwnedIban::new_with` or `OwnedIban::from_print_with`.

### With serde

The `serde` feature is off by default: without it, serde is neither compiled nor in your dependencies. To turn it on:

```toml
iban_validation_rs = { version = "...", features = ["serde"] }
```

An `OwnedIban` is then written as a string in electronic format, and validated when it is read, in electronic or print format
and with the registry countries only.

Accepting the [non-registry countries](#non-registry-countries) is always an explicit choice, and reading with serde gives no
place to make it: an IBAN of Morocco can be written, but not read back. Read it as a `String`, then call
`OwnedIban::new_with(&text, CountrySet::WithNonRegistry)`.

As it is validated again, an IBAN saved earlier can be refused after an update of this crate, if a new registry no longer
allows it. This is rare, and the [changelog](#changes) says when it happens. To load old data whatever the registry, read it
as a `String`, then parse it.

### Coming from `iban_validate`

`OwnedIban` can replace the `Iban` of [iban_validate](https://crates.io/crates/iban_validate) 5.0. Start with
`use iban_validation_rs::OwnedIban as Iban;`, then:

| `iban_validate` | `iban_validation_rs` |
| --- | --- |
| `s.parse::<Iban>()` | The same. Spaces are accepted anywhere, not only after each group of four |
| `electronic_str()` | `as_str()` |
| `bank_identifier()`, `branch_identifier()` | `bank_id()`, `branch_id()` |
| `country_code()`, `check_digits()`, `bban()` | The same, without importing a trait |
| `to_string()`, `format!("{iban}")` | **`format!("{iban:#}")`** |
| `format!("{iban:?}")` | `format!("{iban}")`: here `{:?}` is masked |
| `ParseIbanError` | `ValidationError`, which has other variants |
| `BaseIban` | No equivalent: the country is always checked |
| Feature `serde` | The same. It reads what `iban_validate` wrote, but writes JSON without the spaces |

Check every `to_string()` and `{}`: they still compile, but the text no longer has spaces. This matters if the program takes
parts of it by position, or compares it with text stored earlier.

The two do not always agree:

- Lowercase letters after the check digits: `iban_validate` converts them to uppercase. This crate keeps them where the country
  allows them, and rejects them elsewhere. Call `to_ascii_uppercase()` first if you need to.
- This crate also accepts the territories that the registry lists under a country, such as `AX` or `GP`, and the valid IBANs of
  Brazil, Honduras and Pakistan that `iban_validate` 5.0.1 rejects.
- It rejects the check digits 99: ISO 13616-1 only allows 02 to 98.
- Some bank and branch identifiers differ, such as those of Poland and Albania, as the registry has changed.

## Design Goals

This project is a **validation engine** first. It is built for speed on large volumes, and it also fits an application that
reads IBANs typed by people and keeps them as a typed value.

The primary goals are:

- **Fast validation** of IBANs, reading the input at most twice
- **Zero or minimal allocation** during validation
- **Deterministic performance** with explicit input limits
- **Accurate, country-specific structure validation** based on the official IBAN registry
- **Low dependency footprint** to ease integration in larger systems and FFI contexts

When convenience and speed conflict, the default is the fast and strict behavior, and the convenience is a separate function
or type: nobody pays for what they do not use.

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

This mode accepts IBANs in *print format*, where spaces may appear between characters. Dashes, as in
`DE44-5001-0517-5407-3249-31`, are not in the standard (ISO 13616) but some people write them: they are accepted only when
you ask for it, with `validate_iban_str_print_with_separators` and
`Separators::SpacesAndDashes`.

Characteristics:
- Streaming validation, skipping the separators
- Single-pass processing without allocation
- Explicit input length limit for safety: at most 65 bytes, separators included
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
- **Batch validation and data pipelines**: millions of IBANs in the electronic format, with no allocation.
- **Forms and other text typed by people**: the print functions accept spaces, and dashes if you want them (see
  [Validation Modes](#validation-modes)). The error says what is wrong.
- **Application code, in Rust**: `OwnedIban` is a validated IBAN that you can store in a struct, return or use as a key (see
  [`Iban` or `OwnedIban`](#iban-or-ownediban)).

What the library gives back is in the electronic format, except when you ask `OwnedIban` for the print format with `{:#}`. It
does not generate IBANs or correct its input: a country code in lowercase is rejected, for example.

The BBAN (Basic Bank Account Number, what follows the country code and the check digits) is validated against the structure the registry gives for the country: its length, and the type of character (digit, uppercase letter, or alphanumeric) at every position. The bank and branch identifiers are then read from their registry positions. Checks beyond that structure are intentionally out of scope: national check digits inside the BBAN are not verified, nor whether the bank or branch exists.

The country structures are generated from the official IBAN registry by a Python script, so a new version of the registry needs little or no change to the library code.

## Performance Philosophy

This project treats performance characteristics as part of the public contract.

In particular:
- Validation time is proportional to the number of bytes inspected
- Input normalization (such as space removal) is avoided where possible
- When normalization is required, its cost is explicit and documented
- Benchmarks are included to detect performance regressions over time

As a result, the fast path is strict, and predictable enough for high-throughput systems.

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
correctness guarantees than the default, registry-backed country set. The bank and
branch identifiers also follow `schwifty`; GW and IR have none. For AO, the digits
returned as the branch are, for the [central bank](https://lex.ao/docs/banco-nacional-de-angola/2015/aviso-n-o-6-15-de-20-de-abril/),
"for a purpose defined by the financial institution", and are zeros when not used. With the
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
 - 0.1.35: added `OwnedIban`, a valid IBAN that owns its text: it can be stored, returned and created with `.parse()`, without heap allocation. It prints both formats (`{}` and `{:#}`), and its `Debug` output is masked. Added a guide to switch from the crate `iban_validate`. The crate is now `no_std`. New feature `serde`, off by default, for `OwnedIban`. Added `Separators`, `validate_iban_str_print_with_separators`, `validate_iban_bytes_print_with_separators` and `OwnedIban::from_print_with_separators`, to accept dashes as well as spaces in the print format. `Iban` is now `Clone`, `Eq` and `Hash`. With `non_registry`, corrected the identifiers of Morocco (`MA`): the bank is the first 3 digits and the branch the next 3, instead of 5 and 5; added those of Angola, Comoros, Madagascar and Mozambique (`AO`, `KM`, `MG`, `MZ`), which were missing. The existing functions accept the same IBANs, at the same speed.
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