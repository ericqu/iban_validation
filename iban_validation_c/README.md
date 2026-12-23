# iban_validation_c
A package to facilitate validation of IBANs and getting the bank identifier and branch identifier in C/C++ as a wrapper from Rust.
This is experimental: the API may change without further notice.

## Short example
| Function | Use it to |
| --- | --- |
| `iban_validate_short` | **Preferred.** Validate and get the positions of the bank and branch identifiers, without allocation |
| `iban_validate_span` | Do the same for a buffer that is not null-terminated (a pointer and an exact length) |
| `iban_validate`, `iban_validate_optimized` | Validate only; the second takes the length when it is already known |
| `iban_get_view` | Get pointers into the input for the IBAN and its identifiers, without allocation; valid as long as the input is |
| `iban_new` | Get copies of the IBAN and its identifiers, or `NULL` when invalid; free the result with `iban_free` |

They expect the electronic format: no spaces, and the country code in uppercase.
All are described in [iban_validation.h](include/iban_validation.h).

See below code for illustration:

```c
#include <stdio.h>
#include <string.h>
#include "../include/iban_validation.h"

int main() {
    const char* valid_iban = "CY17002001280000001200527600";
    const char* invalid_iban = "FR1234";
    
    // Test IBAN validation
    int result = iban_validate(valid_iban);
    printf("Valid IBAN: %s - Result: %d (%s)\n", 
           valid_iban, result, iban_error_message(result));
    
    result = iban_validate(invalid_iban);
    printf("Invalid IBAN: %s - Result: %d (%s)\n", 
           invalid_iban, result, iban_error_message(result));
    
    // Test IBAN structure creation
    IbanData* iban_data = iban_new(valid_iban);
    if (iban_data != NULL) {
        printf("\nIBAN Details:\n");
        printf("  IBAN: %s\n", iban_data->iban);
        
        if (iban_data->bank_id != NULL) {
            printf("  Bank ID: %s\n", iban_data->bank_id);
        } else {
            printf("  Bank ID: Not available\n");
        }
        
        if (iban_data->branch_id != NULL) {
            printf("  Branch ID: %s\n", iban_data->branch_id);
        } else {
            printf("  Branch ID: Not available\n");
        }
        
        // Clean up
        iban_free(iban_data);
    } else {
        printf("Failed to create IBAN structure\n");
    }

    // preferred approach, keep the allocation on the c side.

    // calculate length once, otherwise pass 0
    size_t len = strlen(valid_iban);
    // prepare structure with results
    IbanValidationResult result_s;
    //validate
    int status = iban_validate_short(valid_iban, len, &result_s);
    if (status == 1) {
        printf("Valid Iban:\t%s\n", valid_iban);
        if (result_s.bank_e > 0) {
            printf("\tBank ID: %.*s\t\tPositions %d-%d\n",(result_s.bank_e - result_s.bank_s), 
                valid_iban + result_s.bank_s , result_s.bank_s, result_s.bank_e);
        }
        if (result_s.branch_e > 0) {
            printf("\tBranch ID: %.*s\t\tPositions %d-%d\n", (result_s.branch_e - result_s.branch_s),
                valid_iban + result_s.branch_s,  result_s.branch_s, result_s.branch_e);
        }
    } else {
        printf("Failed to validated IBAN structure\n");
    }

    // Print version
    printf("Version %s\n", iban_version());

    return 0;
}
```
See Makefile for compilation of the c/c++ examples, and the examples directory for more examples

## Status codes
Every function above except `iban_new` returns one of these codes. Only `1` means valid: test `status == Valid`, not
`if (status)`, because the errors are negative. `iban_error_message` gives the message of a code.

| Code | Name | Meaning |
| --- | --- | --- |
| 1 | `Valid` | The IBAN is valid |
| 0 | `Invalid` | Invalid for an unspecified reason |
| -1 | `TooShort` | Never returned; will be deprecated and changed in a future release |
| -2 | `MissingCountry` | The input does not start with a country code |
| -3 | `InvalidCountry` | The country code is not recognized |
| -4 | `StructureIncorrect` | A character is not accepted at its position for the country |
| -5 | `InvalidSize` | The length is not the one of the country |
| -6 | `ModuloFailed` | The checksum (mod 97) is incorrect |
| -7 | `InvalidChecksum` | The check digits are 00, 01 or 99, which are never valid |

## CPU requirement
The x86-64 libraries built by `make iban_validation_c_release` need a CPU with AVX2 (x86-64-v3: Intel since 2013, AMD since 2015, except some low-end models).
For an older CPU, build with `make iban_validation_c`, which targets any CPU of the platform.

## Non-registry countries

By default, only the official SWIFT IBAN registry countries validate. The
zero-copy `_ex` entry points (`iban_validate_short_ex`, `iban_validate_optimized_ex`,
`iban_validate_span_ex`, `iban_get_view_ex`) take a `uint32_t flags` argument;
pass `IBAN_ALLOW_NON_REGISTRY` to additionally accept 22 countries whose
account numbers have the shape of an IBAN but are **not** in the official registry
(community-sourced, weaker guarantees). Their output structs (`IbanValidationResultEx`, `IbanDataViewEx`)
add a `result_flags` field with the `IBAN_RESULT_NON_REGISTRY` bit set when the
matched country is one of them:

```c
IbanValidationResultEx result = {0};
int status = iban_validate_short_ex(iban_str, len, IBAN_ALLOW_NON_REGISTRY, &result);
if (status == Valid && (result.result_flags & IBAN_RESULT_NON_REGISTRY)) {
    printf("%s is a non-registry country\n", iban_str);
}
```

`iban_country_is_non_registry(cc)` reports whether a two-letter country code is
one of the non-registry countries. Passing `0` for `flags` (or using the
original, non-`_ex` functions) keeps the existing registry-only behavior.

## Changes
 - 0.1.33: documentation only, no change in behavior. Documented the status codes and which function to use.
 - 0.1.32: `iban_get_view` / `iban_get_view_ex` now reset the view struct on every call. Previously, for a country without a bank or branch identifier (e.g. Germany has no branch), or when validation failed, the view kept a previous call's pointers, or uninitialized memory. Corrected the message for an IBAN of the wrong length. Faster validation: characters are checked with a lookup table instead of one function call each (about 1.2 to 1.3 times faster on valid IBANs, less with `iban_new`, which allocates).
 - 0.1.31: added the Åland Islands (`AX`), which the registry lists under Finland and which were wrongly rejected. `iban_validate_short` / `iban_validate_short_ex` now reset the result struct when validation fails, rather than leaving a previous call's values in it. The `TooShort` error code is never returned; it will be deprecated and changed in a future release. rust updated to 1.100.1.
 - 0.1.30: updated to registry version 103 (a change to Brazil IBAN definition). rust updated to 1.99.0.
 - 0.1.29: added `_ex` variants (`iban_validate_short_ex`, `iban_validate_optimized_ex`, `iban_validate_span_ex`, `iban_get_view_ex`) accepting an `IBAN_ALLOW_NON_REGISTRY` flag, their `*Ex` result structs reporting `IBAN_RESULT_NON_REGISTRY`, and `iban_country_is_non_registry`.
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
 - 0.1.16: improved performance, added territories for GB and FR, and more tests, added WASM (experimental for now), added fuzzer
 - 0.1.15: improved performance (char to bytes) and improved c wrapper doc
 - 0.1.14: fixed error for country code IQ (using pdf instead of technicql input file)
 - 0.1.13: update to the wrapper for a version with less allocation (view-based)
 - 0.1.12: Initial release of the c wrapper