## Benchmark iban_validation_rs against similar libraries
To give a perspective on how the rust crate performs with regards to other similar crates. The other crates can have additional features that iban_validation_rs does not have. Only creating an Iban structure with the validated iban, the bank identifier when present and the branch identifier when present is test.

iban_validation_rs is built from the code of this repository, not from the version published on crates.io.

Here is the output from Criterion (Apple M4 Pro, Rust 1.100.1):

- iban_validate_sd[^1] time:   [115.48 ns __115.55 ns__ 115.62 ns]
- iban_short_sd[^2] time:   [111.58 ns __111.82 ns__ 112.09 ns]
- iban_parser_sd[^3] time:   [702.43 ns __704.20 ns__ 706.08 ns]
- schwifty_sd[^4] time:   [41.438 µs __41.492 µs__ 41.544 µs]
- iban_validation_rs_sd[^5] time:   [20.006 ns __20.018 ns__ 20.029 ns]
- iban_check_sd[^6]  time:   [55.739 ns __55.783 ns__ 55.826 ns]
- use_iban_sd[^7] time:   [133.10 ns __133.25 ns__ 133.41 ns]

[^1]: iban_validate_sd refers to [iban_validate](https://crates.io/crates/iban_validate) in version 5.0.1
[^2]: iban_short_sd refers to [iban](https://crates.io/crates/iban) in version 0.2.0
[^3]: iban_parser_sd refers to [iban_parser](https://crates.io/crates/iban_parser) in version 0.2.2
[^4]: schwifty_sd refers to [schwifty](https://crates.io/crates/schwifty) in version 0.3.2 (the rust crate not the python package)
[^5]: iban_validation_rs_sd refers to this package [iban_validation_rs](../iban_validation_rs/README.md), local code of version 0.1.33
[^6]: iban_check_sd refers to [iban_check](https://docs.rs/iban-check/latest/iban_check/) in version 0.2.0
[^7]: use_iban_sd refers to [use_iban](https://github.com/RustUse/use-finance/tree/main/crates/use-iban) in version 0.1.0 part of use-finance

For the details look in the criterion directory in the iban_validation_bench_rs package.
This report may not be updated for each release, it is more to give a general overview, users of hte library should benchmark the crate in scenario relevant for their use case. 

The crates selected were found by looking for "Iban" on [crates.io](https://crates.io/), filtered to the ones with similar feature as this library. 
If there is any issue please to report it. 
