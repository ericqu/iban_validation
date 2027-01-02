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

### Correctness

Speed means little if the answer is wrong, so the same crates are also checked on the
[conformance corpus](../conformance/README.md). Its IBANs are generated from the SWIFT registry PDF, without using any of
these crates.

<!-- correctness:start -->
Wrong answers on 26112 IBANs (14363 valid, 11749 invalid), from registry version 103:

| Crate | Wrong answers | Valid IBAN refused | Wrong character accepted | Wrong length, country or check digits accepted | Lowercase accepted where not allowed | Check digits 00, 01 or 99 accepted | Panic |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| [iban_validation_rs](https://crates.io/crates/iban_validation_rs) 0.1.35 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| [iban-check](https://crates.io/crates/iban-check) 0.2.0 | 553 | 0 | 0 | 0 | 108 | 445 | 0 |
| [iban_validate](https://crates.io/crates/iban_validate) 5.0.1 | 759 | 519 (3 countries) | 0 | 0 | 100 | 140 | 0 |
| [iban](https://crates.io/crates/iban) 0.2.0 | 2368 | 1885 (12 countries) | 0 | 0 | 98 | 385 | 0 |
| [schwifty](https://crates.io/crates/schwifty) 0.3.2 | 3786 | 2992 (20 countries) | 203 | 0 | 98 | 346 | 147 |
| [use-iban](https://crates.io/crates/use-iban) 0.1.0 | 5108 | 1581 (10 countries) | 2088 | 0 | 1044 | 395 | 0 |
| [iban_parser](https://crates.io/crates/iban_parser) 0.2.2 | 13506 | 0 | 2055 | 1427 | 1022 | 336 | 8666 |
<!-- correctness:end -->

How to read it:

- These are not error rates on real data. The corpus tries every position of every country, and most of its IBANs are made
  to be difficult.
- A wrong answer differs from this version of the registry. A crate based on an older version refuses IBANs of the countries
  that were added or changed since.
- Accepting lowercase can be a choice: some crates convert their input to uppercase first.
- The check digits 00, 01 and 99 must be refused, or some accounts would have two valid IBANs: 00 passes the mod 97 test
  whenever 97 does, 01 whenever 98 does, and 99 whenever 02 does. The standard only allows one of each pair: "the check
  digits can only be in the range [02..98]" (ISO 13616-1:2020, note in 6.3, in the [public preview](https://cdn.standards.iteh.ai/samples/81090/ab77d634b898429f99ee4b13ab8ffe8a/ISO-13616-1-2020.pdf)).
  It is easy to miss: the registry does not repeat it, and the steps for checking an IBAN (6.2) only mention mod 97.
- The corpus is part of this project. If you maintain one of these crates and a result looks wrong or outdated, please open
  an issue.

`make correctness_table` updates the table. The benchmark below prints the details of each crate.

### Many IBANs

`bench_ibv_rs`, above, times one German IBAN. `bench_corpus` runs the same libraries on the IBANs of the corpus:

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
