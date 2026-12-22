## Benchmark iban_validation_rs against similar libraries
To give a perspective on how the rust crate performs with regards to other similar crates. The other crates can have additional features that iban_validation_rs does not have. Only creating an Iban structure with the validated iban, the bank identifier when present and the branch identifier when present is test.

iban_validation_rs is built from the code of this repository, not from the version published on crates.io.

Here is the output from Criterion (Apple M4 Pro, Rust 1.100.1):

- iban_validate_sd[^1] time:   [108.74 ns __108.94 ns__ 109.16 ns]
- iban_short_sd[^2] time:   [106.39 ns __106.67 ns__ 106.95 ns]
- iban_parser_sd[^3] time:   [690.79 ns __692.98 ns__ 695.32 ns]
- schwifty_sd[^4] time:   [41.126 µs __41.195 µs__ 41.265 µs]
- iban_validation_rs_sd[^5] time:   [19.746 ns __19.760 ns__ 19.777 ns]
- iban_check_sd[^6]  time:   [79.040 ns __79.194 ns__ 79.359 ns]
- use_iban_sd[^7] time:   [124.25 ns __124.41 ns__ 124.58 ns]

[^1]: iban_validate_sd refers to [iban_validate](https://crates.io/crates/iban_validate) in version 5.0
[^2]: iban_short_sd refers to [iban](https://crates.io/crates/iban) in version 0.2.0
[^3]: iban_parser_sd refers to [iban_parser](https://crates.io/crates/iban_parser) in version 0.2.2
[^4]: schwifty_sd refers to [schwifty](https://crates.io/crates/schwifty) in version 0.3.2 (the rust crate not the python package)
[^5]: iban_validation_rs_sd refers to this package [iban_validation_rs](../iban_validation_rs/README.md), local code of version 0.1.32
[^6]: iban_check_sd refers to [iban_check](https://docs.rs/iban-check/latest/iban_check/) in version 0.1.0
[^7]: use_iban_sd refers to [use_iban](https://github.com/RustUse/use-finance/tree/main/crates/use-iban) in version 0.1.0 part of use-finance

For the details look in the criterion directory in the iban_validation_bench_rs package.
This report may not be updated for each release, it is more to give a general overview, users of hte library should benchmark the crate in scenario relevant for their use case. 

The crates selected were found by looking for "Iban" on [crates.io](https://crates.io/), filtered to the ones with similar feature as this library. 
If there is any issue please to report it. 
