# iban_validation_c
A package to facilitate validation of IBANs and getting the bank identifier and branch identifier in C/C++ as a wrapper from Rust.
The API can still change until version 1.0: see [Towards 1.0](https://github.com/ericqu/iban_validation#towards-10).

## Short example
This is [examples/example.c](examples/example.c). It shows the three ways to use the library: only validate, also get the
positions of the bank and branch identifiers, or get a copy of them.

```c
#include <stdio.h>
#include <string.h>
#include "../include/iban_validation.h"

int main(void) {
    const char* iban = "CY17002001280000001200527600";
    size_t len = strlen(iban);

    // 1. Only validate: 1 is valid, anything else is an error code
    int status = iban_validate(iban);
    printf("%s: %d (%s)\n", iban, status, iban_error_message(status));

    status = iban_validate("FR1234");
    printf("FR1234: %d (%s)\n", status, iban_error_message(status));

    // Same with a pointer and a length: the text needs no null terminator.
    // The last argument is flags: 0 accepts the countries of the registry only
    status = iban_validate_bytes(iban, len, 0);
    printf("With a length: %d\n", status);

    // Same for the print format, with spaces
    const char* spaced = "CY17 0020 0128 0000 0012 0052 7600";
    status = iban_validate_print(spaced, strlen(spaced), 0);
    printf("With spaces: %d\n", status);

    // 2. Validate and get the positions of the identifiers: nothing is copied
    IbanValidationResultEx result;
    status = iban_validate_span_ex(iban, len, 0, &result);
    if (status == 1) {
        // The end is 0 when the country does not define the identifier
        if (result.bank_e > 0) {
            printf("Bank ID: %.*s\n", result.bank_e - result.bank_s, iban + result.bank_s);
        }
        if (result.branch_e > 0) {
            printf("Branch ID: %.*s\n", result.branch_e - result.branch_s, iban + result.branch_s);
        }
    }

    // 3. Get a copy of the IBAN and of its identifiers, NULL when it is invalid
    IbanData* data = iban_new_ex(iban, 0);
    if (data != NULL) {
        printf("Copy of %s: bank %s, branch %s\n", data->iban,
               data->bank_id ? data->bank_id : "not available",
               data->branch_id ? data->branch_id : "not available");
        iban_free(data);
    }

    printf("Version %s, registry %u\n", iban_version(), (unsigned)iban_registry_version());
    return 0;
}
```

`make iban_validation_c_test` compiles the examples, see the Makefile for the commands. The [examples](examples) directory
also has a C++ example.

## Which function to use
None of these functions copies the IBAN, except `iban_new_ex`. They expect the electronic format, without spaces
(except `iban_validate_print`), and the country code in uppercase. All are described in
[iban_validation.h](include/iban_validation.h).

| Input | Result | Function |
| --- | --- | --- |
| Null-terminated | Status code | `iban_validate` |
| Pointer and length | Status code | `iban_validate_bytes` |
| Pointer and length, with spaces (and dashes with `IBAN_ALLOW_DASHES`) | Status code | `iban_validate_print` |
| Pointer and length | Status code, positions of the identifiers | `iban_validate_span_ex` |
| Null-terminated | Status code, pointers to the identifiers | `iban_get_view_ex` |
| Null-terminated | Copy of the IBAN and of its identifiers | `iban_new_ex` |

The other functions that validate or copy an IBAN are removed in 1.0:

| Removed in 1.0 | Use instead |
| --- | --- |
| `iban_validate_optimized`, `iban_validate_optimized_ex` | `iban_validate_bytes` |
| `iban_validate_short`, `iban_validate_short_ex`, `iban_validate_span` | `iban_validate_span_ex` |
| `iban_get_view` | `iban_get_view_ex` |
| `iban_new` | `iban_new_ex` |

`iban_validate_bytes` and `iban_validate_span_ex` need the length: 0 means empty, not "search for the null terminator".

## CPU requirement
The x86-64 libraries built by `make iban_validation_c_release` need a CPU with AVX2 (x86-64-v3: Intel since 2013, AMD since 2015, except some low-end models).
For an older CPU, build with `make iban_validation_c`, which targets any CPU of the platform.
The Linux ARM64 library runs on any 64-bit ARM CPU, such as AWS Graviton. The macOS one needs an Apple M1 or later.

## Non-registry countries

By default, only the official SWIFT IBAN registry countries validate. The
functions `iban_validate_bytes`, `iban_validate_print` and those ending in `_ex`
take a `uint32_t flags` argument; pass `IBAN_ALLOW_NON_REGISTRY` to additionally
accept 22 countries whose account numbers have the shape of an IBAN but are
**not** in the official registry (community-sourced, weaker guarantees). The
output structs (`IbanValidationResultEx`, `IbanDataViewEx`)
add a `result_flags` field with the `IBAN_RESULT_NON_REGISTRY` bit set when the
matched country is one of them:

```c
IbanValidationResultEx result = {0};
int status = iban_validate_span_ex(iban_str, strlen(iban_str), IBAN_ALLOW_NON_REGISTRY, &result);
if (status == 1 && (result.result_flags & IBAN_RESULT_NON_REGISTRY)) {
    printf("%s is a non-registry country\n", iban_str);
}
```

`iban_country_is_non_registry(cc)` reports whether a two-letter country code is
one of the non-registry countries. With `flags` set to `0`, or in the
functions without `flags`, only the registry countries are accepted.

## Linking
`make iban_validation_c` builds the libraries for the current machine in `target/release`, and
`make iban_validation_c_release` builds those of every platform in `dist/c`.

| Platform | Files | Notes |
| --- | --- | --- |
| Linux (x86-64, ARM64) | `libiban_validation_c.so.0`, and `libiban_validation_c.so` which links to it | Install both. The number is the major version. Needs glibc 2.28 or later |
| macOS | `libiban_validation_c.dylib` | Tell the program where the library is, for example with `-Wl,-rpath,@executable_path` |
| Windows (GNU) | `iban_validation_c.dll`, `libiban_validation_c.dll.a` | Link with the `.dll.a`, ship the `.dll` |

With the static library (`libiban_validation_c.a`) on Linux, add `-lgcc_s -lutil -lrt -lpthread -lm -ldl -lc`.
On Windows (GNU), add `-lkernel32 -lntdll -luserenv -lws2_32 -ldbghelp -lsynchronization`.

## Rules for callers
- Free the result of `iban_new` or `iban_new_ex` with `iban_free` only, never with `free()`, and do not modify its strings.
- In `iban_validate_short` and `iban_validate_optimized`, a length of 0 means "search for the null terminator". For a
  buffer that is not null-terminated and may be empty, use `iban_validate_span_ex` or `iban_validate_bytes`.
- Leave the unused bits of `flags` to 0. `IBAN_ALLOW_DASHES` is one, except for `iban_validate_print`. `iban_validate_bytes` and `iban_validate_print` return
  `IBAN_ERR_INVALID_FLAGS` (-9) for them, and `iban_new_ex` returns NULL. The other functions ignore them, until 1.0.
- All the functions can be called from several threads at once.

## Status codes
Every function that validates an IBAN returns one of these codes, except `iban_new` and `iban_new_ex`, which return NULL
for an invalid IBAN. Only `1` means valid: test `status == 1`, not `if (status)`, because the errors are negative.
`iban_error_message` gives the message of a code.

| Code | Name | Meaning |
| --- | --- | --- |
| 1 | `Valid` | The IBAN is valid |
| 0 | `Invalid` | Invalid: not UTF-8, or a length no IBAN has with `iban_get_view`. Removed in 1.0 |
| -1 | `TooShort` | Never returned. Removed in 1.0 |
| -2 | `MissingCountry` | The input does not start with a country code, or is NULL in the functions older than 0.1.33 |
| -3 | `InvalidCountry` | The country code is not recognized |
| -4 | `StructureIncorrect` | A character is not accepted at its position for the country |
| -5 | `InvalidSize` | The length is not the one of the country |
| -6 | `ModuloFailed` | The checksum (mod 97) is incorrect |
| -7 | `InvalidChecksum` | The check digits are 00, 01 or 99, which are never valid |
| -8 | `IBAN_ERR_NULL_POINTER` | A required pointer is NULL |
| -9 | `IBAN_ERR_INVALID_FLAGS` | `flags` has a bit that the function does not know |

Whether an IBAN is valid is stable. For an invalid IBAN, the code is one of its actual problems. If there are several,
which one is reported is unspecified and may change between functions or versions. `ModuloFailed` is reported only when
the country, length and characters are all correct.

## Changes
 - 0.1.35: corrected the bank and branch identifiers of Morocco (`MA`, a non-registry country): 3 digits each, instead of 5. For `MA64011519000001205000534921` they are now `011` and `519`. Added the identifiers of Angola, Comoros, Madagascar and Mozambique (`AO`, `KM`, `MG`, `MZ`), also non-registry, which were missing. New flag `IBAN_ALLOW_DASHES` for `iban_validate_print`, to ignore dashes as well as spaces.
 - 0.1.34: faster validation in electronic format, no change in behavior: same results and same status codes.
 - 0.1.33: a NULL result pointer is now reported as `IBAN_ERR_NULL_POINTER` (-8) by `iban_validate_short`, `iban_validate_span` and their `_ex` versions, which crashed. Added `iban_validate_bytes`, which only gives a status code for a pointer and a length, `iban_validate_print` for the print format, `iban_new_ex`, which can accept the non-registry countries, and `iban_registry_version`. In these functions, an unknown bit in `flags` is an error, `IBAN_ERR_INVALID_FLAGS` (-9). The macOS library can be moved: a program now needs an rpath to find it (see [Linking](#linking)). The Linux library has a versioned name, `libiban_validation_c.so.0`, and the Windows package includes the import library. Added a Linux ARM64 library. `TooShort`, which is never returned, and several functions will be removed in 1.0, see [Which function to use](#which-function-to-use). Documented what a status code means when an IBAN has several problems. Documented the status codes and which function to use.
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