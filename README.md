# IBAN Validation

[![CI](https://github.com/ericqu/iban_validation/actions/workflows/ci.yml/badge.svg)](https://github.com/ericqu/iban_validation/actions/workflows/ci.yml)
[![Crates.io](https://img.shields.io/crates/v/iban_validation_rs.svg)](https://crates.io/crates/iban_validation_rs)
[![Downloads](https://img.shields.io/crates/d/iban_validation_rs.svg)](https://crates.io/crates/iban_validation_rs)
[![docs.rs](https://img.shields.io/docsrs/iban_validation_rs)](https://docs.rs/iban_validation_rs)
[![PyPI](https://img.shields.io/pypi/v/iban_validation_py.svg?label=pypi%20iban_validation_py)](https://pypi.org/project/iban_validation_py/)
[![PyPI](https://img.shields.io/pypi/v/iban_validation_polars.svg?label=pypi%20iban_validation_polars)](https://pypi.org/project/iban_validation_polars/)
[![MSRV](https://img.shields.io/badge/MSRV-1.85-blue.svg)](#minimum-supported-rust-version)
[![License: MIT](https://img.shields.io/crates/l/iban_validation_rs.svg)](LICENSE)

Validate IBANs and extract bank and branch identifiers, in **Rust, Python, Polars, C and WASM**,
or straight from the **command line**.
No allocation on the hot path, country structures generated from the
official SWIFT IBAN registry (v103, Sep 2026).

**4.5 ns per validation in Rust** — 12x faster than the next fastest crate, and the Polars plugin
validates a column ~200x faster than schwifty. [Details below.](#performance)

## Quickstart

### Rust

```sh
cargo add iban_validation_rs
```

```rust
use iban_validation_rs::{validate_iban_str, Iban, OwnedIban};

// Just a yes/no answer:
assert!(validate_iban_str("DE44500105175407324931").is_ok());

// Or parse once and read the identifiers back:
let iban = Iban::new("DE44500105175407324931").unwrap();
assert_eq!(iban.get_iban(), "DE44500105175407324931");
assert_eq!(iban.bank_id(), Some("50010517"));

// Or keep it: `OwnedIban` owns its text, without a heap allocation.
let iban: OwnedIban = "DE44500105175407324931".parse().unwrap();
```

### Python

```sh
pip install iban_validation_py
```

```python
from iban_validation_py import IbanValidation, validate_iban

assert validate_iban("AL47212110090000000235698741") is True

iban = IbanValidation("AL47212110090000000235698741")
print(iban.stored_iban, iban.iban_bank_id, iban.iban_branch_id)
```

### Polars

```sh
pip install iban_validation_polars
```

```python
import polars as pl
from iban_validation_polars import is_valid_iban, process_ibans_struct

# adds the columns valid_iban, bank_id and branch_id
df.with_columns(validated=process_ibans_struct("iban_column")).unnest("validated")

# or only whether each IBAN is valid, which is faster
df.filter(is_valid_iban("iban_column"))
```

### Command line

```sh
cargo install iban_validation_cli
```

```sh
$ echo DE44500105175407324931 | iban_validation_cli
DE44500105175407324931	valid	50010517	-
```

Reads standard input or a file, one IBAN per line, and exits non-zero when any of them is
invalid. `--format csv` writes a header and an error column for loading into a dataframe.
[Details.](iban_validation_cli/README.md)

Also available for [C/C++](iban_validation_c/README.md) and
[WebAssembly](iban_validation_wasm/README.md).

## Performance

Validating one IBAN and extracting the bank and branch identifiers.

**Rust crates** (Criterion, lower is better):

| Crate | Time |
| --- | --- |
| **iban_validation_rs** | **4.5 ns** |
| [iban_check](https://docs.rs/iban-check/latest/iban_check/) 0.2.0 | 56 ns |
| [iban](https://crates.io/crates/iban) 0.2.0 | 108 ns |
| [iban_validate](https://crates.io/crates/iban_validate) 5.0.1 | 116 ns |
| [use_iban](https://github.com/RustUse/use-finance) 0.1.0 | 127 ns |
| [iban_parser](https://crates.io/crates/iban_parser) 0.2.2 | 687 ns |
| [schwifty](https://crates.io/crates/schwifty) 0.3.2 | 40,982 ns |

This is a German IBAN, which has only digits. In a column of random IBANs, one takes 5 ns on the same machine when the
positions that accept both digits and letters hold digits, and 32 ns when one of them holds a letter. On the x86-64
servers of GitHub, this is 8 to 15 ns and 41 to 57 ns.

**Python, single call** (pytest-benchmark):

| Library | Time | Relative |
| --- | --- | --- |
| **iban_validation_py** | **67 ns** | 1.0x |
| [schwifty](https://github.com/mdomke/schwifty) | 2,885 ns | 43x slower |
| [python-stdnum](https://arthurdejong.org/python-stdnum/) | 9,481 ns | 141x slower |

**Whole Polars column** (100,000 rows, read from a CSV file) — this is what the plugin exists for:

| Approach | Time | Relative |
| --- | --- | --- |
| **iban_validation_polars**, `process_ibans_struct` | **3.8 ms** | 1.0x |
| **iban_validation_polars**, `is_valid_iban` (validity only) | **2.4 ms** | 1.6x faster |
| **iban_validation_polars**, `process_ibans` and `split_exact` | **8.1 ms** | 2.1x slower |
| iban_validation_py via `map_elements` | 332 ms | 88x slower |
| schwifty | 781 ms | 207x slower |
| python-stdnum | 1,534 ms | 406x slower |

Measured with version 0.1.34 on an Apple M4 Pro, with Python 3.14, Polars 2.2.0 and schwifty 2026.11.4.
The Polars version matters for a CSV file this small: since 2.1.0 Polars reads it in a few uneven
pieces, one with 71% of the rows, and a piece is processed by one core. With Polars 2.0.0 the plugin
takes 1.8 ms and 3.1 ms. From about a million rows, the Polars versions are equivalent.

Full methodology and raw output: [Rust benchmarks](iban_validation_bench_rs/README.md),
[Python benchmarks](iban_validation_bench_py/README.md). These numbers come from one machine and
are refreshed occasionally rather than every release — benchmark your own workload before relying
on them.

## Minimum Supported Rust Version

Rust **1.85** (edition 2024). The MSRV is verified in CI on every push.

## WASM
While experimental the library can be tested as JS/WASM here: https://ericqu.github.io/iban_validation/

## Structure
The primary validation logic is written in Rust in the iban_validation_rs project. There is a Criterion benchmark to validate if changes are affecting performance positively. Two projects depend on it: the iban_validation_py, a Python wrapper using Maturin to compile, which is intended to be published in PyPI. A small example in Python is included. The iban_validation_polars is a wrapper into a Polars plugin, compiling through Maturin and published on Pypi, a short example is provided. Three further projects also depend on the core crate: iban_validation_wasm, a WebAssembly/JS wrapper (see [WASM](#wasm)), iban_validation_c, a C/C++ FFI wrapper, and iban_validation_cli, a dependency-free command line front end for trying the library or using it from a shell pipeline without writing code.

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
you ask for it, with `Separators` in Rust, `allow_dashes` in Python,
`IBAN_ALLOW_DASHES` in C and `--allow-dashes` on the command line.

Characteristics:
- Streaming validation, skipping the separators
- Single-pass processing without allocation
- Explicit input length limit for safety: at most 65 bytes, separators included
- Slightly lower performance due to mandatory per-byte inspection

Because spaces must be inspected and skipped, this mode is **inherently slower** than strict validation. This cost is fundamental and not an implementation artifact.

This mode is intended for:
- Ingesting user-provided data
- Transitional systems where normalization is not guaranteed


## Use Cases
- **Batch validation and data pipelines**: millions of IBANs in the electronic format, with no allocation.
- **Forms and other text typed by people**: the print functions accept spaces, and dashes if you want them (see
  [Validation Modes](#validation-modes)). The error says what is wrong.
- **Application code, in Rust**: `OwnedIban` is a validated IBAN that you can store in a struct, return or use as a key (see
  [its README](iban_validation_rs/README.md#iban-or-ownediban)).

What the library gives back is in the electronic format, except when you ask `OwnedIban` for the print format with `{:#}`. It
does not generate IBANs or correct its input: a country code in lowercase is rejected, for example.

The BBAN (Basic Bank Account Number, what follows the country code and the check digits) is validated against the structure the registry gives for the country: its length, and the type of character (digit, uppercase letter, or alphanumeric) at every position. The bank and branch identifiers are then read from their registry positions. Checks beyond that structure are intentionally out of scope: national check digits inside the BBAN are not verified, nor whether the bank or branch exists.

The country structures are generated from the official IBAN registry by a Python script, so a new version of the registry needs little or no change to the library code.

## Errors

Whether an IBAN is valid is stable. For an invalid IBAN, the error is one of its actual problems. If there are several,
which one is reported is unspecified and may change between functions or versions. `ModuloIncorrect` is reported only when
the country, length and characters are all correct.

## Registry versions

| Package version | IBAN registry |
| --- | --- |
| 0.1.30 and later | 103 |
| 0.1.28 to 0.1.29 | 102 |
| 0.1.23 to 0.1.27 | 101 |
| 0.1.22 | 100 |
| 0.1.3 to 0.1.21 | 99 |

The version is available in the code: `REGISTRY_VERSION` in Rust and Python, `iban_registry_version()` in C, and
`iban_validation_cli --version`.

Only the latest major version gets registry updates.

## Towards 1.0

Version 1.0 makes the API stable. It does not change which IBANs are valid. A dependency on `0.1` does not move to 1.0
by itself: change it to `1` when you are ready.

From 1.0.0, the Rust, Python, Polars, C and command line packages follow [semantic versioning](https://semver.org), with
one version number for all of them:

| Version | What it can contain |
| --- | --- |
| Patch (1.0.x) | Bug fixes, performance, dependency updates |
| Minor (1.x.0) | New functions or options, a new IBAN registry, a higher minimum version of Rust, Python or Polars |
| Major (x.0.0) | Removed or changed API |

A new registry can change which IBANs are valid, and their bank and branch identifiers. For the command line package, only
the command line is covered, not its Rust API. The WASM package stays experimental and is not covered.

These changes are planned for 1.0. Most of the replacements already work, so you can prepare your code now:

| Rust | Use instead |
| --- | --- |
| `ValidationError::TooShort` is removed | Nothing: it is never returned |
| The fields `iban_bank_id` and `iban_branch_id` of `Iban` become private | `bank_id()` and `branch_id()` |
| The fields `bank_id_pos_*` and `branch_id_pos_*` of `IbanFields` become private | `bank_id_range()` and `branch_id_range()` |
| The validation functions no longer return a `bool`, which is always `true`: `validate_iban_str` returns `Result<(), ValidationError>` | `is_ok()` works before and after 1.0 |
| `{:?}` on an `Iban` hides most of the IBAN, as it does for `OwnedIban` | `get_iban()`, `bank_id()` and `branch_id()` |
| `ValidationError` and `CountrySet` become `#[non_exhaustive]` | Add a `_ =>` arm when you `match` on them; before 1.0, the compiler may report it as unreachable |

| Python | Use instead |
| --- | --- |
| `ERROR_TOO_SHORT` is removed | Nothing: it is never returned. The other codes keep their values |

| C | Use instead |
| --- | --- |
| `iban_validate_optimized` and `iban_validate_optimized_ex` are removed | `iban_validate_bytes`: a length of 0 means empty, not "search for the null terminator" |
| `iban_validate_short` and `iban_validate_short_ex` are removed | `iban_validate_span_ex`, with the same remark on the length |
| `iban_validate_span`, `iban_get_view` and `iban_new` are removed, with `IbanValidationResult` and `IbanDataView` | The `_ex` version, with `flags` set to 0 |
| An unknown bit in `flags` gives `IBAN_ERR_INVALID_FLAGS` (-9) in all the functions, instead of being ignored in some | Leave the unused bits to 0 |
| The code `TooShort` (-1) is removed | Nothing: it is never returned |
| The code `Invalid` (0) is removed | These inputs give -3, -4 or -5. Test `status == 1` for a valid IBAN |
| A NULL input gives `IBAN_ERR_NULL_POINTER` (-8) instead of -2 | Test `status == 1` for a valid IBAN |
| `Valid`, `Invalid`, `StringView` and the other names without a prefix are renamed, as they can clash with other code | The new names come with 1.0; the values do not change |

## Performance Philosophy

This project treats performance characteristics as part of the public contract.

In particular:
- Validation time is proportional to the number of bytes inspected
- Input normalization (such as space removal) is avoided where possible
- When normalization is required, its cost is explicit and documented
- Benchmarks are included to detect performance regressions over time

As a result, the fast path is strict, and predictable enough for high-throughput systems.


## Testing

Unit and property tests (`proptest`) run with `make test`. The generated country structures are
checked against their source files (the registry, and the CSV file of the `non_registry` countries),
at every position, and property tests (Hypothesis) cover the Python and Polars packages. The Rust library is also
checked on the 26,272 IBANs of [conformance/](conformance/README.md), generated from the PDF of the registry. The Rust library and the C API are
also fuzzed with libFuzzer and AddressSanitizer by `make fuzz` (nightly, see
[fuzz/README.md](fuzz/README.md)). Past crashes are kept in `fuzz/regressions/` and replayed by
`make test`. The all-platform release builds first run `make release_check` (tests + fuzzing).
`make iban_validation_c_test`, also part of `make test`, compiles the C header and examples and runs the C tests.
`make coverage` measures the Rust, C, CLI, Python and Polars tests together (needs `cargo-llvm-cov`)
and writes the report to `target/llvm-cov/html`.

The GitHub workflow "Other platforms" runs the tests on Windows and Linux ARM. Start it by hand from the Actions page,
before a release.

To change the version of the packages, edit `version` in `Cargo.toml`, then run `make update_version` (`make test` and
the release targets also do it).

To update the registry, download the PDF and the text file from the
[SWIFT site](https://www.swift.com/standards/data-standards/iban-international-bank-account-number), change `version` in
`Cargo.toml`, then run `make update_registry PDF=... TXT=...`. It stops before changing anything if the two files disagree.
Then it does the rest, and prints what changed for the users, for the changelogs.
The [test IBANs](conformance/README.md) are made from the PDF and the country structures from the text file: they do
not use the generated country structures, so `make test` compares two independent readings of the registry.

## Credits
Some of the Makefile were inspired by the makefiles on the [Polars project](https://github.com/pola-rs/polars).

## Comparison with similar libraries
In the iban_validation_bench_rs, benchmark of similar crates published on crates.io is presented. 
While this library prioritizes performance and correctness, other libraries may provide more, such as the national check digits or the name of the bank.
See [details](iban_validation_bench_rs/README.md). Similar benchmarking was done on Python libraries see [details](iban_validation_bench_py/README.md).

## Changes
- 0.1.35: corrected the bank and branch identifiers of Morocco (`MA`, a non-registry country): 3 digits each, instead of 5. For `MA64011519000001205000534921` they are now `011` and `519`, in all the packages. Added the identifiers of Angola, Comoros, Madagascar and Mozambique (`AO`, `KM`, `MG`, `MZ`), also non-registry, which were missing. Which IBANs are valid does not change. Rust: new type `OwnedIban`, a validated IBAN that owns its text, without heap allocation, with an optional `serde` feature, and a [guide](iban_validation_rs/README.md#coming-from-iban_validate) to switch from the crate `iban_validate`. The print format functions can ignore dashes as well as spaces, if you ask for it: `Separators` in Rust, `allow_dashes` in Python and Polars, `IBAN_ALLOW_DASHES` in C, `--allow-dashes` in the CLI. Polars: the expressions can also ignore spaces (`print_format`), and the new expression `format_iban` writes IBANs in groups of four. The existing functions are as fast as before. The Rust tests now include 26,272 IBANs generated from the PDF of the registry, see [conformance/](conformance/README.md).
- 0.1.34: faster validation, no change to which IBANs are valid. An IBAN is now checked with one weighted sum instead of one table lookup per character, unless it has a letter where its country accepts both digits and letters. In Rust, most IBANs take 4 to 5 times less time (measured on x86-64 and Apple M4). Polars: new expression `is_valid_iban`, which returns a Boolean, and `process_ibans_struct` no longer copies the valid IBANs. WASM: no significant change, unless it is built with SIMD, see its README.
- 0.1.33: preparation for 1.0, see [Towards 1.0](#towards-10). Added the version of the registry to Rust, Python, C and the CLI. Rust: added `validate_iban_bytes_with`, for input that is not known to be UTF-8, and `Iban::bank_id()` and `Iban::branch_id()`. Polars: the plugin no longer needs a private module of polars at run time. C: a NULL result pointer is an error instead of a crash, the shared libraries can be moved to another folder, a new library for Linux ARM64, and new functions `iban_validate_bytes`, `iban_validate_print` and `iban_new_ex`. Documented what an error means when an IBAN has several problems. Corrected what is checked in the BBAN (the length and the type of character at every position, not only the length), and the documentation of `Iban`, which borrows its input instead of owning a copy. Clearer READMEs for every package.
- 0.1.32: iban_validation_polars is now built as one wheel per platform for all Python versions from 3.10 (abi3), so it also installs on future Python versions. It has a new expression, `process_ibans_struct`, which returns a struct and is the fastest way to get the three columns; `process_ibans` is about 2 times faster. Python: `IbanValidation` is about 1.4 times faster to create. C: `iban_get_view` / `iban_get_view_ex` reset the view on every call instead of keeping a previous call's pointers. CLI: a leading byte order mark is ignored, `| head` stops quietly, and each IBAN is validated once. Corrected the error message for an IBAN of the wrong length. Faster validation: characters are checked with a lookup table instead of one function call each (in Rust, about 1.3 to 1.9 times faster on valid IBANs). `Cargo.lock` is now committed and builds use it (`--locked`): run `make update_deps` to update dependencies, and `cargo update --workspace` after changing the version number.
- 0.1.31: added the Åland Islands (`AX`), which the registry lists under Finland and which were wrongly rejected; territories are now read from the registry file instead of a hardcoded list. `make fuzz` fuzzes the Rust API, the C FFI and a C harness; seeds and past crashes are replayed by `make test`, and the release builds run tests and fuzzing first. Fixed in the C wrapper: `iban_validate_short` / `iban_validate_short_ex` now reset the result struct when validation fails, rather than leaving a previous call's values in it. Note: `ValidationError::TooShort` (and the matching C/Python `TooShort` error code) is never returned; it will be deprecated and changed in a future release. rust updated to 1.100.1.
- 0.1.30: updated to registry version 103 (a change to Brazil IBAN definition). rust updated to 1.99.0.
- 0.1.29: added iban_validation_cli, a command line front end installable with `cargo install iban_validation_cli`. `non_registry` countries are now a runtime opt-in (`CountrySet`, `validate_iban_str_with`, `validate_iban_str_print_with`, `Iban::new_with`) rather than folded into the default lookup whenever the feature is compiled in; added `is_non_registry_country` and `NON_REGISTRY_COUNTRIES`. Upgrade to polars 0.55.2 and rust 1.98.1.
 - 0.1.28: upgraded to polars 0.54.4, rust 1.96.1, update to iban registry version 102 from Jun 2026 (no significant changes for this package)
 - 0.1.27: upgraded to polars 0.53.0, rust 1.93.1
 - 0.1.26: added user_friendly iban validation (handle spaces), added compile time checks, and updated to rust 1.93, dropping python 3.9, adding python 3.14
 - 0.1.25: added forbidden checksums in the validation
 - 0.1.24: update to the python interface only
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
 - 0.1.13: technical update to polars 0.48.1 and pyo3 0.24.
 - 0.1.12: added the c/c++ wrapper.
 - 0.1.11: eliminated rust dependecies (rust code generated from Python instead of Hash and Serde).
 - 0.1.9: improve mod97 perf (reduce memory needed).
 - 0.1.8: improve mod97 perf (cpu memory tradeoff).
 - 0.1.7: improve performance related to the Iban structure again.
 - 0.1.6: improve performance related to the Iban structure.
 - 0.1.5: improve documentation and add support to Python 3.13.
 - 0.1.4: technical update; updated polars dependency to polars 0.46.0, and py03 0.23 impacting only the Python packages.
 - 0.1.3: Updated to latest [Iban Register](https://www.swift.com/standards/data-standards/iban-international-bank-account-number) v99 from Dec 2024.
