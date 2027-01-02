# iban_validation_cli

A command line front end for [iban_validation_rs](https://crates.io/crates/iban_validation_rs):
read IBANs from standard input or a file, print whether each one is valid along with the bank
and branch identifiers the registry defines for its country.

It exists so the library can be tried, or dropped into a shell pipeline, without writing any
code. Like the core crate it has no dependencies (argument parsing included).

## Install

```sh
cargo install iban_validation_cli
```

The installed binary carries the crate's name, `iban_validation_cli`.

## Use

```sh
$ echo DE44500105175407324931 | iban_validation_cli
DE44500105175407324931	valid	50010517	-

$ printf 'AL47212110090000000235698741\nAL4721211009000000023569874Q\n' | iban_validation_cli
AL47212110090000000235698741	valid	212	11009
AL4721211009000000023569874Q	invalid	The calculated mod97 for the iban indicates an incorrect Iban
```

Text output is tab separated: `iban`, `valid`/`invalid`, then the bank and branch identifiers
(`-` where the country defines none), or the reason when the IBAN is rejected.

CSV output adds a header and an error column, for loading straight into a dataframe:

```sh
$ iban_validation_cli --format csv ibans.txt
iban,valid,bank_id,branch_id,error
DE44500105175407324931,valid,50010517,,
FR1234,invalid,,,The length of the input Iban does not match the length for that country
```

`--quiet` reports through the exit code only, which is what you want in a check step:

```sh
$ iban_validation_cli --quiet ibans.txt && echo "all good"
```

## Options

| Option | Effect |
| --- | --- |
| `-f`, `--format <text\|csv>` | Output format, default `text` |
| `-q`, `--quiet` | Print nothing; the exit code carries the result |
| `--print-format` | Accept print format input, removing spaces before validating |
| `--allow-dashes` | Same as `--print-format`, and dashes are removed too |
| `--non-registry` | Also accept the 22 community-sourced, non-registry countries |
| `-h`, `--help` | Usage |
| `-V`, `--version` | Version, including the IBAN registry the data was generated from |

`FILE` is read one IBAN per line and empty lines are skipped. When it is absent or is `-`,
standard input is read. A UTF-8 byte order mark at the start of the input is ignored.

## Exit codes

| Code | Meaning |
| --- | --- |
| `0` | Every IBAN read was valid (including when nothing was read) |
| `1` | At least one IBAN was invalid |
| `2` | The arguments or the input file could not be used |
| `141` | The output was closed early, as in `\| head`, before every IBAN was checked |

## Notes

Validation is the strict electronic-format path of the core crate, so an IBAN written with
spaces is rejected unless `--print-format` is passed, and one written with dashes unless `--allow-dashes` is. The country code
must be in uppercase. The non-registry countries are
community-sourced rather than SWIFT-registered and are therefore opt-in, matching the
`CountrySet` behaviour of the other wrappers.

Only the command line (options, output and exit codes) is stable. The functions and types of the crate exist for its own
tests and may change in any version.

## Changes
 - 0.1.35: corrected the bank and branch identifiers of Morocco (`MA`, a non-registry country): 3 digits each, instead of 5. For `MA64011519000001205000534921` they are now `011` and `519`. Added the identifiers of Angola, Comoros, Madagascar and Mozambique (`AO`, `KM`, `MG`, `MZ`), also non-registry, which were missing. New option `--allow-dashes`, which removes dashes as well as spaces before validating.
 - 0.1.34: faster validation, no change in behavior.
 - 0.1.33: `--version` also gives the version of the registry as a number. Documented that the country code must be in uppercase.
 - 0.1.32: a UTF-8 byte order mark at the start of the input no longer makes the first IBAN invalid. Closing the output early (`| head`) stops quietly with exit code 141 instead of printing an error. Each IBAN is validated once instead of twice when printing. Corrected the message for an IBAN of the wrong length.
 - 0.1.31: added the Åland Islands (`AX`), which the registry lists under Finland and which were wrongly rejected. rust updated to 1.100.1.
 - 0.1.30: updated to registry version 103 (a change to Brazil IBAN definition). rust updated to 1.99.0.
 - 0.1.29: initial release.
