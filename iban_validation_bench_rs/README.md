## Benchmark iban_validation_rs against similar libraries
To give a perspective on how the rust crate performs with regards to other similar crates. The other crates can have additional features that iban_validation_rs does not have. Only creating an Iban structure with the validated iban, the bank identifier when present and the branch identifier when present is test.

iban_validation_rs is built from the code of this repository, not from the version published on crates.io.

Here is the output from Criterion (Apple M4 Pro, Rust 1.101.0):

- iban_validate_sd[^1] time:   [115.49 ns __115.57 ns__ 115.68 ns]
- iban_short_sd[^2] time:   [107.76 ns __107.97 ns__ 108.20 ns]
- iban_parser_sd[^3] time:   [685.61 ns __686.84 ns__ 688.19 ns]
- schwifty_sd[^4] time:   [40.944 µs __40.982 µs__ 41.021 µs]
- iban_validation_rs_sd[^5] time:   [4.5085 ns __4.5150 ns__ 4.5217 ns]
- iban_check_sd[^6]  time:   [55.601 ns __55.640 ns__ 55.679 ns]
- use_iban_sd[^7] time:   [127.34 ns __127.44 ns__ 127.55 ns]

[^1]: iban_validate_sd refers to [iban_validate](https://crates.io/crates/iban_validate) in version 5.0.1
[^2]: iban_short_sd refers to [iban](https://crates.io/crates/iban) in version 0.2.0
[^3]: iban_parser_sd refers to [iban_parser](https://crates.io/crates/iban_parser) in version 0.2.2
[^4]: schwifty_sd refers to [schwifty](https://crates.io/crates/schwifty) in version 0.3.2 (the rust crate not the python package)
[^5]: iban_validation_rs_sd refers to this package [iban_validation_rs](../iban_validation_rs/README.md), local code of version 0.1.34
[^6]: iban_check_sd refers to [iban_check](https://docs.rs/iban-check/latest/iban_check/) in version 0.2.0
[^7]: use_iban_sd refers to [use_iban](https://github.com/RustUse/use-finance/tree/main/crates/use-iban) in version 0.1.0 part of use-finance

### Many IBANs, and correctness

`bench_ibv_rs`, above, times one German IBAN. `bench_corpus` runs the same libraries on the 26,272 IBANs of the
[conformance corpus](../conformance/README.md), which come from the SWIFT registry PDF:

```sh
cargo bench -p iban_validation_bench_rs --bench bench_corpus
```

It first prints the wrong answers of every library, and stops if iban_validation_rs has any. It then times each library on
the same 2,000 IBANs of each kind, from all countries in a random order:

| Workload | IBANs |
| --- | --- |
| `corpus_valid_digits` | Valid, with digits where both digits and letters are allowed, as in most real IBANs |
| `corpus_valid_letters` | Valid, with random digits and letters there: the slow case for iban_validation_rs |
| `corpus_invalid` | Invalid, for all the reasons in the corpus |

The time is for the 2,000 IBANs; Criterion also gives the number of IBANs per second. A library that panics on some of these
IBANs is skipped, and the output says so.

For the details look in the criterion directory in the iban_validation_bench_rs package.
This report may not be updated for each release, it is more to give a general overview, users of hte library should benchmark the crate in scenario relevant for their use case. 

The crates selected were found by looking for "Iban" on [crates.io](https://crates.io/), filtered to the ones with similar feature as this library. 
If there is any issue please to report it. 
