# iban_validation_py
A package to facilitate validation of IBANs and getting the bank identifier and branch identifier in Python.

## Installation
```bash
pip install iban_validation_py
```
The x86-64 wheels need a CPU with AVX2 (x86-64-v3: Intel since 2013, AMD since 2015, except some low-end models).
On an older CPU, or a virtual machine that hides AVX2, install from source: `pip install --no-binary iban_validation_py iban_validation_py` (needs Rust).

## Short examples

There are four ways to validate an IBAN:

| Electronic format (no spaces) | Print format (spaces ignored, and dashes if asked) | Result |
| --- | --- | --- |
| `validate_iban` | `validate_print_iban` | `True` or `False` |
| `validate_iban_with_error` | `validate_print_iban_with_error` | `(valid, message)`, the message is empty when valid |
| `validate_iban_error_code` | `validate_print_iban_error_code` | 0 when valid, otherwise one of the [error codes](#error-codes) |
| `IbanValidation` | | an object with the IBAN and its bank and branch identifiers |

`IbanValidation` does **not** raise an exception for an invalid IBAN: all its attributes are `None`, so check
`stored_iban` before using the others. For a valid IBAN, `iban_bank_id` or `iban_branch_id` is `None` when the country
does not define that identifier.

The country code must be in uppercase: `de44500105175407324931` is invalid.

```python
import iban_validation_py
from iban_validation_py import IbanValidation

result = iban_validation_py.validate_iban('AL47212110090000000235698741')
assert(result is True)
result = iban_validation_py.validate_iban('AL47212110090000000235698741VV')
assert(result is False)
result, message = iban_validation_py.validate_iban_with_error('AL47212110090000000235698741VV')
assert(result is False)
assert(message == 'IBAN Validation failed: The length of the input Iban does not match the length for that country')   

# Using error codes
error_code = iban_validation_py.validate_iban_error_code('AL47212110090000000235698741')
assert(error_code == iban_validation_py.ERROR_VALID)

error_code = iban_validation_py.validate_iban_error_code('AL47212110090000000235698741VV')
assert(error_code == iban_validation_py.ERROR_INVALID_SIZE)

# Check specific error types
if error_code == iban_validation_py.ERROR_MISSING_COUNTRY:
    print("IBAN missing country code")
elif error_code == iban_validation_py.ERROR_INVALID_COUNTRY:
    print("Invalid country code")
elif error_code == iban_validation_py.ERROR_STRUCTURE_INCORRECT:
    print("IBAN structure doesn't match country requirements")
elif error_code == iban_validation_py.ERROR_INVALID_SIZE:
    print("IBAN length doesn't match country requirements")
elif error_code == iban_validation_py.ERROR_MODULO_INCORRECT:
    print("IBAN checksum is incorrect")
elif error_code == iban_validation_py.ERROR_INVALID_CHECKSUM:
    print("IBAN check digits are 00, 01 or 99, which are never valid")

result = iban_validation_py.validate_print_iban('AL47 2121 1009 0000 0002 3569 8741')
assert result is True
# Dashes are accepted only when you ask for them
result = iban_validation_py.validate_print_iban('AL47-2121-1009-0000-0002-3569-8741', allow_dashes=True)
assert result is True

# Valid IBAN
iban = IbanValidation('AL47212110090000000235698741')
assert('AL47212110090000000235698741' == iban.stored_iban)
assert('212' == iban.iban_bank_id)
assert('11009' == iban.iban_branch_id)

# Invalid IBAN: no exception, every attribute is None
iban = IbanValidation('FR1234')
assert(iban.stored_iban is None)
assert(iban.iban_bank_id is None)
```

## Non-registry countries

By default, only the official SWIFT IBAN registry countries validate. Pass the
keyword-only `allow_non_registry=True` to any validation function, or to
`IbanValidation`, to additionally accept 22 countries whose account numbers
have the shape of an IBAN but are **not** in the official registry (community-sourced, weaker guarantees):

```python
iban_validation_py.validate_iban("AO49012345678901234567890")  # False (default)
iban_validation_py.validate_iban("AO49012345678901234567890", allow_non_registry=True)  # True

iban = IbanValidation("AO49012345678901234567890", allow_non_registry=True)
assert iban.is_non_registry is True

# the set of two-letter codes accepted only with allow_non_registry=True
assert "AO" in iban_validation_py.NON_REGISTRY_COUNTRIES
```

`allow_non_registry` defaults to `False` everywhere, so existing code is unaffected.

## Error Codes

The `validate_iban_error_code` and `validate_print_iban_error_code` functions return the following error codes:

- `ERROR_VALID` (0): The IBAN is valid
- `ERROR_TOO_SHORT` (1): Never returned, a short input gives `ERROR_MISSING_COUNTRY` or `ERROR_INVALID_SIZE`. Removed in 1.0
- `ERROR_MISSING_COUNTRY` (2): The IBAN doesn't start with a two-letter country code
- `ERROR_INVALID_COUNTRY` (3): The country code is not recognized
- `ERROR_STRUCTURE_INCORRECT` (4): The IBAN structure doesn't match the country's requirements
- `ERROR_INVALID_SIZE` (5): The IBAN length doesn't match the expected length for that country
- `ERROR_MODULO_INCORRECT` (6): The IBAN checksum (mod97) is incorrect
- `ERROR_INVALID_CHECKSUM` (7): The check digits are one of the forbidden values (00, 01 or 99)

Whether an IBAN is valid is stable. For an invalid IBAN, the error is one of its actual problems. If there are several,
which one is reported is unspecified and may change between functions or versions. `ERROR_MODULO_INCORRECT` is reported only when
the country, length and characters are all correct.

`REGISTRY_VERSION` is the version of the IBAN registry the country data comes from, e.g. 103.

## Type hints

The package ships inline type stubs (`__init__.pyi`) and a PEP 561 `py.typed` marker,
so editors and type checkers (mypy, pyright) resolve the signatures of every function
and of `IbanValidation` without any extra stub package.

## Credit
Cheers to the [Pyo3 Maturin](https://github.com/PyO3/maturin) project! It made this package possible.

## Changes
 - 0.1.35: corrected the bank and branch identifiers of Morocco (`MA`, a non-registry country): 3 digits each, instead of 5. For `MA64011519000001205000534921` they are now `011` and `519`. Added the identifiers of Angola, Comoros, Madagascar and Mozambique (`AO`, `KM`, `MG`, `MZ`), also non-registry, which were missing. The `validate_print_*` functions have a new option, `allow_dashes=True`, to ignore dashes as well as spaces.
 - 0.1.34: faster validation in Rust, no change in behavior. Creating an `IbanValidation` takes about 1.4 times less time.
 - 0.1.33: added `REGISTRY_VERSION`. `ERROR_TOO_SHORT`, which is never returned, will be removed in 1.0; the other codes keep their values. An input whose first two characters include a non-ASCII one, such as `€`, is now reported as `ERROR_INVALID_COUNTRY` instead of `ERROR_MISSING_COUNTRY`. Documented what an error code means when an IBAN has several problems. Documented that `IbanValidation` does not raise an exception for an invalid IBAN, and the `validate_print_iban*` functions.
 - 0.1.32: corrected the error message for an IBAN of the wrong length (it said the length "does match"). `IbanValidation` is about 1.4 times faster to create, and about 1.7 times faster when its fields are read too: it keeps a reference to the string it is given instead of copying it. The `validate_print_iban_*` functions now report most IBANs of the wrong length as `ERROR_INVALID_SIZE` instead of `ERROR_STRUCTURE_INCORRECT`.
 - 0.1.31: added the Åland Islands (`AX`), which the registry lists under Finland and which were wrongly rejected. The `TooShort` error code is never returned; it will be deprecated and changed in a future release. rust updated to 1.100.1.
 - 0.1.30: updated to registry version 103 (a change to Brazil IBAN definition). rust updated to 1.99.0.
 - 0.1.29: added the `ERROR_INVALID_CHECKSUM` (7) constant, which `validate_iban_error_code` could already return; added inline type stubs (`py.typed` + `__init__.pyi`) so the package is typed for mypy/pyright; added opt-in `allow_non_registry` keyword argument (default `False`) to every validation function and to `IbanValidation`, plus `IbanValidation.is_non_registry` and the `NON_REGISTRY_COUNTRIES` constant.
 - 0.1.28: upgraded to polars 0.54.4, rust 1.96.1, update to iban registry version 102 from Jun 2026 (no significant changes for this package)
 - 0.1.27: upgraded to polars 0.53.0, rust 1.93.1
 - 0.1.26: added user_friendly iban validation (handle spaces), added compile time checks, and updated to rust 1.93, dropping python 3.9, adding python 3.14
 - 0.1.25: added forbidden checksums in the validation
 - 0.1.24: added `validate_iban_error_code` function to return specific error codes for validation failures.
 - 0.1.23: upgraded to latest Iban register (version 101), only change Portugal (no branch anymore). updated to rust 1.92.0.
 - 0.1.22: upgraded to latest Iban register (version 100), only Albania (AL) and Poland (PL) have changes affecting this project. updated to rust 1.91.1.
 - 0.1.21: upgraded to polars 0.52.0, rust 1.91, improved internal data structure. Enable modern CPU instruction on x86 (x86-64-v3) and Mac (M1) for python, polars and c packages.
 - 0.1.20: technical update upgraded to polars 0.51.0, rust 1.90
 - 0.1.19: technical update upgraded to polars 0.50.0, rust 1.89
 - 0.1.18: technical update upgraded to polars 0.49.1, pyo3 0.25, rust 1.88
 - 0.1.17: memory usage reduced.
 - 0.1.16: improved performance, added territories for GB and FR, and more tests, added WASM (experimental for now), added fuzzer.
 - 0.1.15: improved performance (char to bytes) and improved c wrapper doc.
 - 0.1.14: fixed error for country code IQ (using pdf instead of technicql input file).
 - 0.1.11: eliminated rust dependecies (rust code generated from Python instead of Hash and Serde).
 - 0.1.9: improve mod97 perf (reduce memory needed).
 - 0.1.8: improve mod97 perf (cpu memory tradeoff).
 - 0.1.7: improve performance related to the Iban structure again.
 - 0.1.6: improve performance related to the Iban structure.
 - 0.1.5: added support to Python 3.13.
 - 0.1.4: technical update; updated polars dependency to polars 0.46.0, and py03 0.23 impacting only the Python packages.