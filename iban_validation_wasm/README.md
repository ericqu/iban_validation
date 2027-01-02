# Iban Validation WASM
Validate IBANs and get their bank and branch identifiers in JavaScript, with the Rust library compiled to WebAssembly.
It is experimental. Try it in the [demo page](https://ericqu.github.io/iban_validation/), whose source is
[index.html](index.html).

## Build
From the root of the repository, with [wasm-pack](https://github.com/rustwasm/wasm-pack) installed:

```sh
wasm-pack build iban_validation_wasm --target web --release       # for a browser, without a bundler
wasm-pack build iban_validation_wasm --target bundler --release   # for a bundler such as webpack
```

WebAssembly SIMD makes `validate_iban_js` about 1.3 times faster. It is off by default, as older browsers cannot load
such a module (it needs Chrome 91, Firefox 89, Safari 16.4, Node.js 16.4 or later). To turn it on:

```sh
RUSTFLAGS="-C target-feature=+simd128" wasm-pack build iban_validation_wasm --target web --release
```

The JavaScript module, its TypeScript definitions and the `.wasm` file are written to `iban_validation_wasm/pkg`.

## Use
With the `web` target, call `init` once before the other functions:

```js
import init, { validate_iban_js, parse_iban_js } from "./pkg/iban_validation_wasm.js";

await init();

validate_iban_js("DE44500105175407324931"); // true

const iban = parse_iban_js("AL47212110090000000235698741");
iban.iban;      // "AL47212110090000000235698741"
iban.bank_id;   // "212", undefined when the country defines none
iban.branch_id; // "11009", undefined when the country defines none
```

An invalid IBAN **throws**: `validate_iban_js` never returns `false`. The value thrown is a string, not an `Error`:

```js
try {
  validate_iban_js("FR1234");
} catch (message) {
  console.log(message); // "Validation error: The length of the input Iban does not match ..."
}
```

Both functions expect the electronic format: remove the spaces and convert the country code to uppercase first.

## Non-registry countries

By default, only the official SWIFT IBAN registry countries validate. Pass
`true` as the optional `allow_non_registry` argument to `validate_iban_js` or
`parse_iban_js` to additionally accept 22 countries whose account numbers
have the shape of an IBAN but are **not** in the official registry (community-sourced, weaker guarantees):

```js
validate_iban_js("AO49012345678901234567890");        // throws (default, registry-only)
validate_iban_js("AO49012345678901234567890", true);   // true

const parsed = parse_iban_js("AO49012345678901234567890", true);
parsed.is_non_registry; // true

non_registry_countries_js(); // ["AO", "BF", ...]
```

The argument defaults to `false`/omitted, so existing calls are unaffected.

## Changes
 - 0.1.35: corrected the bank and branch identifiers of Morocco (`MA`, a non-registry country): 3 digits each, instead of 5. For `MA64011519000001205000534921` they are now `011` and `519`. Added the identifiers of Angola, Comoros, Madagascar and Mozambique (`AO`, `KM`, `MG`, `MZ`), also non-registry, which were missing.
 - 0.1.34: documented the SIMD build. No change in behavior.
 - 0.1.33: documentation only, no change in behavior. Added how to build and use the package, and that an invalid IBAN throws.
 - 0.1.32: corrected the error message for an IBAN of the wrong length (it said the length "does match"). Faster validation: characters are checked with a lookup table instead of one function call each.
 - 0.1.31: added the Åland Islands (`AX`), which the registry lists under Finland and which were wrongly rejected. rust updated to 1.100.1.
 - 0.1.30: updated to registry version 103 (a change to Brazil IBAN definition). rust updated to 1.99.0.
 - 0.1.29: added an opt-in `allow_non_registry` argument (default `false`) to `validate_iban_js` and `parse_iban_js`, plus `JsIban.is_non_registry` and `non_registry_countries_js()`.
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
 - 0.1.16: initial release of the WASM/JS wrapper.
