# IBAN Validation for Polars (iban_validation_polars)
A high-performance Polars plugin for validating IBANs (International Bank Account Numbers) and extracting bank/branch identifiers leveraging Polars Multi-threaded feature and performance.

## Quick Start
```python
import polars as pl
from iban_validation_polars import process_ibans_struct

df = pl.DataFrame(
    {"iban": ["AL47212110090000000235698741", "DE44500105175407324931", "FR1234"]}
)

# adds the columns valid_iban, bank_id and branch_id
print(df.with_columns(validated=process_ibans_struct("iban")).unnest("validated"))
```
```
┌──────────────────────────────┬──────────────────────────────┬──────────┬───────────┐
│ iban                         ┆ valid_iban                   ┆ bank_id  ┆ branch_id │
│ ---                          ┆ ---                          ┆ ---      ┆ ---       │
│ str                          ┆ str                          ┆ str      ┆ str       │
╞══════════════════════════════╪══════════════════════════════╪══════════╪═══════════╡
│ AL47212110090000000235698741 ┆ AL47212110090000000235698741 ┆ 212      ┆ 11009     │
│ DE44500105175407324931       ┆ DE44500105175407324931       ┆ 50010517 ┆ null      │
│ FR1234                       ┆ null                         ┆ null     ┆ null      │
└──────────────────────────────┴──────────────────────────────┴──────────┴───────────┘
```

It also works on a lazy query, here on a CSV file of yours with a column `iban`, processed by the streaming engine:

```python
result = (
    pl.scan_csv("ibans.csv")
    .with_columns(validated=process_ibans_struct("iban"))
    .unnest("validated")
    .collect(engine="streaming")
)
```
## Features
✅ Fast IBAN validation (Rust-powered)

✅ Bank identifier extraction

✅ Branch identifier extraction

✅ IBANs in print format, with spaces or dashes, and formatting in groups of four

✅ Support for all IBAN countries (SWIFT Registry v103)

✅ Zero-copy operations where possible

## Installation
```bash 
pip install iban-validation-polars
```
The x86-64 wheels need a CPU with AVX2 (x86-64-v3: Intel since 2013, AMD since 2015, except some low-end models).
On an older CPU, or a virtual machine that hides AVX2, install from source: `pip install --no-binary iban-validation-polars iban-validation-polars` (needs Rust).

## Polars compatibility
<!-- polars-compat:start -->
iban_validation_polars 0.1.35 works with Python polars 1.25.0 to 2.2.0 (tested: 2.2.0, 2.1.0, 2.0.0, 1.44.2, 1.43.2, 1.42.1, 1.41.2, 1.40.1, 1.39.3, 1.38.1, 1.37.1, 1.36.1, 1.35.2, 1.34.0, 1.33.1, 1.32.3, 1.31.0, 1.30.0, 1.29.0, 1.28.1, 1.27.1, 1.26.0, 1.25.2, 1.25.0).
<!-- polars-compat:end -->

## Performance Benchmarks
This polars plugin was the principal objective of this library; the benchmarks [here](../iban_validation_bench_py/README.md) highlight how much faster it is to use the plugin than to call the Python library with `map_elements` (about 90 times faster with `process_ibans_struct`, 40 times with `process_ibans`).

## API Reference
Four functions validate IBANs. They take the same parameters and accept the same IBANs, and differ by what they return:

 - `process_ibans_struct(expr, **options) -> pl.Expr`: a struct. The fastest way to get three columns.
 - `process_ibans(expr, **options) -> pl.Expr`: the same three values in a comma-separated string.
 - `is_valid_iban(expr, **options) -> pl.Expr`: a Boolean. The fastest when the identifiers are not needed.
 - `format_iban(expr, **options) -> pl.Expr`: the IBAN in groups of four, to show it to people.

A fifth one, `country_status`, tells whether the country is in the registry, see [Non-registry countries](#non-registry-countries).

Parameters:

 - `expr`: a column name or a Polars expression, of type `pl.String`, containing IBANs in electronic format.
    - Electronic format only, no spaces or separators, unless you use one of the options below.
    - The country code must be uppercase. Lowercase letters are accepted only where the country's definition allows them.
    - Length: 15 to 33 characters depending on the country, as per the registry definition.

Options, all `False` by default:

 - `print_format`: ignores spaces, see [IBANs with spaces or dashes](#ibans-with-spaces-or-dashes).
 - `allow_dashes`: ignores dashes and spaces.
 - `allow_non_registry`: see [Non-registry countries](#non-registry-countries).

### Result of `process_ibans_struct`

A struct with the `pl.String` fields `valid_iban`, `bank_id` and `branch_id`. Use `unnest` to get three columns, as in
the [Quick Start](#quick-start), or `.struct.field("bank_id")` to get one.

| Input | `valid_iban` | `bank_id` | `branch_id` |
| --- | --- | --- | --- |
| Valid, bank and branch defined | `"AL47212110090000000235698741"` | `"212"` | `"11009"` |
| Valid, no branch for the country | `"DE44500105175407324931"` | `"50010517"` | null |
| Invalid, or null | null | null | null |

### Result of `process_ibans`

A `pl.String` with three comma-separated fields, `iban,bank_id,branch_id`:

| Input | Output |
| --- | --- |
| Valid, bank and branch defined | `"AL47212110090000000235698741,212,11009"` |
| Valid, no branch for the country | `"DE44500105175407324931,50010517,"` |
| Invalid | `""` |
| Null | null |

To get three columns, `process_ibans_struct` is faster than `.str.split_exact(",", 2)`. After such a split, a missing
identifier of a valid IBAN is an empty string, while an invalid IBAN gives an empty first field and nulls in the other two.

### Result of `is_valid_iban`

A `pl.Boolean`: true or false, and null for a null. Use it directly in a filter:

```python
df.filter(is_valid_iban("iban"))   # only the valid IBANs
df.filter(~is_valid_iban("iban"))  # only the invalid ones, without the nulls
```

### Result of `format_iban`

A `pl.String`: `"DE44 5001 0517 5407 3249 31"` for `"DE44500105175407324931"`, and null for an invalid IBAN or a null.

### IBANs with spaces or dashes

```python
from iban_validation_polars import format_iban, is_valid_iban, process_ibans_struct

df = pl.DataFrame({"iban": ["DE44 5001 0517 5407 3249 31", "DE44-5001-0517-5407-3249-31"]})

df.select(
    spaces=is_valid_iban("iban", print_format=True),  # true, false
    dashes=is_valid_iban("iban", allow_dashes=True),  # true, true
    iban=process_ibans_struct("iban", allow_dashes=True).struct.field("valid_iban"),  # DE44500105175407324931, twice
    print=format_iban("iban", allow_dashes=True),  # DE44 5001 0517 5407 3249 31, twice
)
```

The separators can be anywhere, and a text longer than 65 characters is refused. `process_ibans` and
`process_ibans_struct` return the IBAN without them. Leave these options off for a column in electronic format: it is
faster, and it shows the IBANs which are not clean. When you need them, they are faster than removing the separators
with `str.replace_all` first.

### Input column type

The column given to the plugin must be a `pl.String`. Other types are not converted and raise a
`polars.exceptions.ComputeError`. For Categorical, Enum, Struct and Decimal columns the message is only
`the plugin panicked`.

Only the column given to the plugin matters: the dataframe can have other columns of any type. If the IBANs are stored as
Categorical or Enum, cast them first:

```python
process_ibans(pl.col("ibans").cast(pl.String))
```

## Non-registry countries

By default, only the official SWIFT IBAN registry countries validate. Pass
`allow_non_registry=True` to any of the four functions above to additionally accept 22
countries whose account numbers have the shape of an IBAN but are **not** in the official
registry (community-sourced, weaker guarantees):

```python
df.with_columns(
    validated=process_ibans_struct("ibans", allow_non_registry=True)
).unnest("validated")
```

`allow_non_registry` defaults to `False`, so existing pipelines are unaffected.

Use `country_status(expr, *, print_format=False, allow_dashes=False) -> pl.Expr` to classify each IBAN as
`"registry"`, `"non_registry"`, or `"invalid"` (null stays null) without needing to decide
`allow_non_registry` up front - filter or group on the result in pure Polars:

```python
from iban_validation_polars import country_status

df.with_columns(status=country_status("ibans"))
```



## Common Use cases
 - Data Cleaning pipeline  (see pandera_example.md)
 - Data validation report
 - Extracting valid IBANs only, with `df.filter(is_valid_iban("iban"))`

## Error Handling
An invalid IBAN never raises an exception: it gives nulls with `process_ibans_struct`, an empty string with `process_ibans`, a null with `format_iban`, false with `is_valid_iban` and `"invalid"` with `country_status`.
Only a column that is not a `pl.String` is an error, see [Input column type](#input-column-type).

## Credits
Cheers to the [pyo3-polars project](https://github.com/pola-rs/pyo3-polars)! It made this library possible.

## Changes
 - 0.1.35: corrected the bank and branch identifiers of Morocco (`MA`, a non-registry country): 3 digits each, instead of 5. For `MA64011519000001205000534921` they are now `011` and `519`. Added the identifiers of Angola, Comoros, Madagascar and Mozambique (`AO`, `KM`, `MG`, `MZ`), also non-registry, which were missing. All the expressions can read IBANs with spaces (`print_format=True`) or with dashes and spaces (`allow_dashes=True`), and the new expression `format_iban` writes them in groups of four. By default, nothing changes: same results, same speed.
 - 0.1.34: added `is_valid_iban`, which returns a Boolean: the fastest expression when the identifiers are not needed. `process_ibans_struct` no longer copies the valid IBANs: `valid_iban` shares the text of the input. All the expressions are faster: on a mix of countries and one core, `process_ibans_struct` and `country_status` about 2 times, `process_ibans` 1.4 to 1.9 times. Same results as before.
 - 0.1.33: the package no longer imports a private module of polars at run time. The Quick Start example no longer needs a file from the repository.
 - 0.1.32: added `process_ibans_struct`, which returns the validated IBAN and the two identifiers in a struct. It is faster than splitting the string of `process_ibans`, which is unchanged. iban_validation_polars is now built as one wheel per platform for all Python versions from 3.10 (abi3), so it also installs on future Python versions. No change in performance from this. `process_ibans` is about 2 times faster and `country_status` about 1.6 times faster: they no longer allocate for each row, and characters are checked with a lookup table. Corrected the documentation of the result (a comma-separated string, not a struct) and documented the accepted column type. A Categorical, Enum, Struct or Decimal column now raises a `ComputeError` instead of aborting the Python process.
 - 0.1.31: added the Åland Islands (`AX`), which the registry lists under Finland and which were wrongly rejected. declared the minimum Python polars version (`polars>=1.25.0`) and documented the tested Python polars versions. rust updated to 1.100.1.
 - 0.1.30: updated to registry version 103 (a change to Brazil IBAN definition). rust updated to 1.99.0.
 - 0.1.29: added opt-in `allow_non_registry` keyword argument (default `False`) to `process_ibans`, plus a new `country_status` expression classifying IBANs as "registry" / "non_registry" / "invalid".
 - 0.1.28: upgraded to polars 0.54.4, rust 1.96.1, update to iban registry version 102 from Jun 2026 (no significant changes for this package)
 - 0.1.26: added user_friendly iban validation (handle spaces), added compile time checks, and updated to rust 1.93, dropping python 3.9, adding python 3.14
 - 0.1.25: added forbidden checksums in the validation
 - 0.1.24: update to the python interface only
 - 0.1.23: upgraded to latest Iban register (version 101), only change Portugal (no branch anymore). updated to rust 1.92.0.
 - 0.1.22: upgraded to latest Iban register (version 100), only Albania (AL) and Poland (PL) have changes affecting this project. updated to rust 1.91.1.
 - 0.1.21: upgraded to polars 0.52.0, rust 1.91, improved internal data structure. Enable modern CPU instruction on x86 (x86-64-v3) and Mac (M1) for python, polars and c packages.
 - 0.1.20: technical update upgraded to polars 0.51.0, rust 1.90
 - 0.1.19: technical update upgraded to polars 0.50.0, rust 1.89. Improved Polars documentation.
 - 0.1.18: technical update upgraded to polars 0.49.1, pyo3 0.25, rust 1.88
 - 0.1.17: memory usage reduced.
 - 0.1.16: improved performance, added territories for GB and FR, and more tests, added WASM (experimental for now), added fuzzer.
 - 0.1.15: improved performance (char to bytes) and improved c wrapper doc.
 - 0.1.13: technical update to polars 0.48.1 and pyo3 0.24.
 - 0.1.11: eliminated rust dependencies (rust code generated from Python instead of Hash and Serde).
 - 0.1.9: improve mod97 perf (reduce memory needed).
 - 0.1.8: improve mod97 perf (cpu memory tradeoff).
 - 0.1.7: improve performance related to the Iban structure again.
 - 0.1.6: improve performance related to the Iban structure.
 - 0.1.5: add support for Python 3.13.
 - 0.1.4: technical update; updated polars dependency to polars 0.46.0, pyo3-polars 0.20, and py03 0.23.
