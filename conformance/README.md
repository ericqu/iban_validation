# IBAN library conformance test

Checks IBAN libraries against the SWIFT IBAN registry, including which characters are allowed at every position.

## Files

- `corpus.csv`: the test IBANs, with the expected answer and identifiers
- `registry.csv`: structure of each country, read from the PDF (`n` digit, `a` upper-case letter, `c` letter or digit)
- `generate.py`: rebuilds both files from a registry PDF
- `run.py`: tests the libraries and writes `results.md`
- `runners/`: small programs for the Rust and JavaScript libraries

## With the Rust tests and benchmarks

    cargo test -p iban_validation_rs --test conformance_corpus
    cargo bench -p iban_validation_bench_rs --bench bench_corpus

The benchmark first prints the wrong answers of every library and stops if `iban_validation_rs` has any. It then times
them on 2,000 IBANs of each kind: valid with digits, valid with letters, and invalid. A library that panics on some of
these IBANs is skipped, and the output says so.

`corpus.csv` is read by splitting on commas: no field may contain a comma or a quote.

## Compare the published libraries, in Python, Rust and JavaScript

    pip install -r requirements.txt
    (cd runners/js && npm install)      # optional, needs Node
    python run.py                       # the Rust crates need cargo

Libraries that are missing are skipped.

## When SWIFT publishes a new registry

Download the PDF and the text file from swift.com, change the version in `Cargo.toml`, then, from the root of the project:

    make update_registry PDF=path/to/registry.pdf TXT=path/to/registry.txt

It checks the two files against each other, and stops before changing anything if they disagree. Then it updates the Rust
table, this corpus, the table of registry versions and the table of wrong answers in the READMEs, and prints what changed
for the users. See `iban_validation_preprocess/update_registry.py`.

To rebuild only the corpus: `python generate.py path/to/iban-registry.pdf`. It stops with an error if it misreads a
structure, length or example. If SWIFT changes the list of territories, update `TERRITORIES` at the top of the file.

## How to read the results

- All test IBANs are synthetic, except each country's published SWIFT example.
- Check digits are recomputed for every misplaced letter or digit, so only a structure check can reject it.
- `c` allows lower case according to the registry. Accepting lower case elsewhere usually means that the library
  converts its input to upper case first, which is a design choice more than an error.
- 00, 01 and 99 satisfy mod 97 whenever 97, 98 and 02 do, so accepting them gives two valid IBANs to the same account. The
  check digits "can only be in the range [02..98]": ISO 13616-1:2020, note in 6.3,
  page 3 of the [public preview](https://cdn.standards.iteh.ai/samples/81090/ab77d634b898429f99ee4b13ab8ffe8a/ISO-13616-1-2020.pdf).
  The registry PDF does not repeat this rule.
- Territory prefixes (JE, MQ and so on) are reported but not scored, because sources disagree on them.
- National check digits are not tested, and are switched off in python-stdnum and ibantools.
- Countries outside the registry, such as Morocco, are not tested.
- A valid format does not prove that an account exists.
