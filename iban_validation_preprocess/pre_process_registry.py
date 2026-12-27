import re
from pathlib import Path

import polars as pl

pl.Config.set_tbl_cols(15)
pl.Config.set_tbl_rows(45)
output_source_file = "iban_validation_rs/data/iban_sourcefile.txt"
output_rust_codegen = "iban_validation_rs/src/iban_definition.rs"
non_registry_inputfile = "iban_validation_preprocess/iban_registry_non_registry.csv"


def find_registry_file(folder: Path = Path(__file__).parent) -> Path:
    """The registry file to use: the only iban_registry_v*.txt next to this script.
    Older versions belong in previous_data/."""
    files = sorted(folder.glob("iban_registry_v*.txt"))
    if len(files) != 1:
        found = ", ".join(f.name for f in files) or "none"
        raise FileNotFoundError(
            f"Expected exactly one iban_registry_v*.txt in {folder}, found: {found}"
        )
    return files[0]


def registry_version(registry_file: Path) -> int:
    """103 for iban_registry_v103.txt."""
    m = re.fullmatch(r"iban_registry_v(\d+)\.txt", Path(registry_file).name)
    if m is None:
        raise ValueError(f"No registry version in the file name {registry_file}")
    return int(m.group(1))


# preprocess and check iban structure
def process_iban_structure(i_structure_e: str):
    iso3166 = i_structure_e[0:2]
    i = 2
    next_exclamation = 0
    while i_structure_e.find("!", i) > 0:
        next_exclamation = i_structure_e.find("!", i)
        num = int(i_structure_e[i:next_exclamation])
        letter = str(i_structure_e[next_exclamation + 1 : next_exclamation + 2])
        iso3166 = str(iso3166) + num * letter
        i = next_exclamation + 2
    return iso3166


def pre_process_filename(inputfile, output_source_file):
    file_path = Path(inputfile)
    filename = file_path.name  # Get the filename from the path
    with open(output_source_file, "w") as f:
        f.write(filename)


TERRITORIES_ROW = "Country code includes other countries/territories"


def parse_territories(cell: str) -> list[str]:
    """Country codes listed in one cell of the registry's TERRITORIES_ROW, e.g.
    'GF, MF (French part), PM' -> ['GF', 'MF', 'PM']. 'N/A' means none."""
    if cell is None or cell.strip() in ("", "N/A"):
        return []
    codes = []
    for item in cell.split(","):
        m = re.fullmatch(r"([A-Z]{2})(?:\s*\([^)]*\))?", item.strip())
        # Fail rather than silently drop a territory if the registry wording changes.
        if m is None:
            raise ValueError(f"Unexpected entry {item!r} in '{TERRITORIES_ROW}': {cell!r}")
        codes.append(m.group(1))
    return codes


def get_territory_mapping(df: pl.DataFrame) -> pl.DataFrame:
    """Map each country that has territories to itself and to every territory the
    registry lists for it: those codes share the country's IBAN structure."""
    prefix_col = "IBAN prefix country code (ISO 3166)"
    prefixes = df[prefix_col].to_list()
    pairs = []
    for country, cell in zip(prefixes, df[TERRITORIES_ROW].to_list()):
        territories = parse_territories(cell)
        if territories:
            pairs += [(country, code) for code in [country, *territories]]

    new_codes = [code for _, code in pairs]
    clashes = [c for o, c in pairs if c != o and c in prefixes]
    if clashes or len(new_codes) != len(set(new_codes)):
        raise ValueError(f"Territory codes defined more than once: {sorted(new_codes)}")

    return pl.DataFrame(
        pairs, schema=["original_code", "new_code"], orient="row"
    )


def get_df_from_input(inputfile):
    df = pl.scan_csv(inputfile, separator="\t", quote_char='"', n_rows=25)

    header = df.select(df.collect_schema().names()[0]).collect().to_series().to_list()
    df = df.collect().transpose(include_header=False, column_names=header).slice(1)

    territory_mapping = get_territory_mapping(df)

    pre_df = (
        df.with_columns(
            pl.when(pl.col("IBAN prefix country code (ISO 3166)") == "IQ")
            .then(pl.lit("5-7"))
            .otherwise(pl.col("Branch identifier position within the BBAN"))
            .alias("Branch identifier position within the BBAN")
        )
        .with_columns(
            pl.col("IBAN structure")
            .map_elements(process_iban_structure, return_dtype=pl.String)
            .alias("iban_struct"),
            pl.when(pl.col("IBAN prefix country code (ISO 3166)") == "IQ")
            .then(pl.lit("1-4"))
            .otherwise(
                pl.col("Bank identifier position within the BBAN").str.strip_chars()
            )
            .alias("Bank identifier position within the BBAN"),
            pl.col("Branch identifier position within the BBAN")
            .str.split_exact(by="-", n=1)
            .struct.rename_fields(["branch_id_pos_s", "branch_id_pos_e"])
            .alias("fields")
            .struct.unnest(),
            pl.col("IBAN length").cast(pl.UInt16),
        )
        .with_columns(
            pl.col("Bank identifier position within the BBAN")
            .str.slice(0, 1)
            .str.to_integer(strict=False)
            .cast(pl.UInt16)
            .alias("bank_id_pos_s"),
            pl.col("Bank identifier position within the BBAN")
            .str.slice(2)
            .str.to_integer(strict=False)
            .cast(pl.UInt16)
            .alias("bank_id_pos_e"),
            pl.col("branch_id_pos_s").str.to_integer(strict=False).cast(pl.UInt16),
            pl.col("branch_id_pos_e").str.to_integer(strict=False).cast(pl.UInt16),
        )
        .with_columns(
            pl.col("IBAN electronic format example")
            .str.slice(
                3 + pl.col("bank_id_pos_s"),
                pl.col("bank_id_pos_e") + 1 - pl.col("bank_id_pos_s"),
            )
            .alias("bank_id")
        )
        .rename(
            {
                "IBAN prefix country code (ISO 3166)": "ctry_cd",
                "IBAN length": "iban_len",
            }
        )
        .join(
            territory_mapping, left_on="ctry_cd", right_on="original_code", how="left"
        )
        .with_columns(
            pl.coalesce([pl.col("new_code"), pl.col("ctry_cd")]).alias("ctry_cd")
        )
        .drop("new_code")
        .with_columns(
            (pl.col("ctry_cd") + pl.col("iban_struct").str.slice(2)).alias(
                "iban_struct"
            )
        )
        .with_columns(
            (
                pl.col("iban_struct").str.slice(4)
                + pl.col("iban_struct").str.slice(0, 4)  # .alias('temp_is')
            )
        )
        .with_columns(
            pl.col("ctry_cd").map_elements(
                lambda x: [ord(c) for c in x], return_dtype=pl.List(pl.UInt16)
            )
        )
        .select(
            [
                "ctry_cd",
                "iban_len",
                "bank_id_pos_s",
                "bank_id_pos_e",
                "branch_id_pos_s",
                "branch_id_pos_e",
                "iban_struct",
            ]
        )
    )
    return pre_df


def get_non_registry_df_from_input(inputfile):
    """Load the non-registry IBAN countries CSV into the same
    schema produced by get_df_from_input, so the two can feed the same
    codegen helpers. No territory remapping applies to this data source."""
    import csv

    def parse_pos(pos: str):
        if not pos:
            return None, None
        start, end = pos.split("-")
        return int(start), int(end)

    rows = []
    with open(inputfile, newline="") as f:
        for record in csv.DictReader(f):
            iban_struct = process_iban_structure(record["iban_structure"])
            iban_struct = iban_struct[4:] + iban_struct[0:4]
            bank_id_pos_s, bank_id_pos_e = parse_pos(record["bank_id_pos"])
            branch_id_pos_s, branch_id_pos_e = parse_pos(record["branch_id_pos"])
            rows.append(
                {
                    "ctry_cd": [ord(c) for c in record["country_code"]],
                    "iban_len": int(record["iban_length"]),
                    "bank_id_pos_s": bank_id_pos_s,
                    "bank_id_pos_e": bank_id_pos_e,
                    "branch_id_pos_s": branch_id_pos_s,
                    "branch_id_pos_e": branch_id_pos_e,
                    "iban_struct": iban_struct,
                }
            )

    return pl.DataFrame(
        rows,
        schema={
            "ctry_cd": pl.List(pl.UInt16),
            "iban_len": pl.UInt16,
            "bank_id_pos_s": pl.UInt16,
            "bank_id_pos_e": pl.UInt16,
            "branch_id_pos_s": pl.UInt16,
            "branch_id_pos_e": pl.UInt16,
            "iban_struct": pl.String,
        },
    )


def generate_iban_fields_array(rows, array_name: str) -> tuple[str, list[str]]:
    """Build the `pub static {array_name}: [IbanFields; N] = [...]` literal plus
    a compile-time length assertion per row."""
    entries = []
    assertions = []
    for row in rows:
        ctry_cd = row["ctry_cd"]
        iban_len = row["iban_len"]
        bank_id_pos_s = (
            f"Some({row['bank_id_pos_s']})"
            if row["bank_id_pos_s"] is not None
            else "None"
        )
        bank_id_pos_e = (
            f"Some({row['bank_id_pos_e']})"
            if row["bank_id_pos_e"] is not None
            else "None"
        )
        branch_id_pos_s = (
            f"Some({row['branch_id_pos_s']})"
            if row["branch_id_pos_s"] is not None
            else "None"
        )
        branch_id_pos_e = (
            f"Some({row['branch_id_pos_e']})"
            if row["branch_id_pos_e"] is not None
            else "None"
        )
        iban_struct = row["iban_struct"]

        country_str = (
            chr(ctry_cd[0]) + chr(ctry_cd[1]) if isinstance(ctry_cd, list) else "??"
        )
        assertions.append(
            f"assert!({array_name}[{len(entries)}].bban_structure.len() + 4 == {iban_len}); // {country_str}"
        )

        entries.append(
            """    IbanFields {{
        ctry_cd: [{}, {}], // "{}" {} characters
        bank_id_pos_s: {},
        bank_id_pos_e: {},
        branch_id_pos_s: {},
        branch_id_pos_e: {},
        bban_structure: &{},
    }},""".format(
                ctry_cd[0],
                ctry_cd[1],
                country_str,
                iban_len,
                bank_id_pos_s,
                bank_id_pos_e,
                branch_id_pos_s,
                branch_id_pos_e,
                generate_bban_structure(iban_struct),
            )
        )

    array_code = "pub static {}: [IbanFields; {}] = [\n".format(array_name, len(entries))
    array_code += "\n".join(entries)
    array_code += "\n];\n"
    return array_code, assertions


def generate_bban_structure(iban_struct: str) -> str:
    """Rust array of the character class (N, A or C) of each BBAN position.

    iban_struct is the expanded structure with the country code and check digits moved
    to the end, e.g. "nnnnnnnnnnnnnnnnnnDEnn"; those last 4 are the same for every
    country and handled by the library."""
    bban = iban_struct[:-4]
    unknown = set(bban) - set("nac")
    if unknown:
        raise ValueError(f"Unexpected character classes {unknown} in {iban_struct!r}")
    return "[" + ", ".join(bban.upper()) + "]"


def pre_process_to_rust(inputfile, output_rust_codegen, non_registry_inputfile=None):
    pre_df = get_df_from_input(inputfile)

    # official min/max drive the public consts; non-registry data must fit
    # within these bounds but never widens them.
    iban_min_len = pre_df.select(pl.min("iban_len")).item()
    iban_max_len = pre_df.select(pl.max("iban_len")).item()

    non_registry_df = None
    if non_registry_inputfile is not None:
        non_registry_df = get_non_registry_df_from_input(non_registry_inputfile)
        if len(non_registry_df) > 0:
            non_registry_min_len = non_registry_df.select(pl.min("iban_len")).item()
            non_registry_max_len = non_registry_df.select(pl.max("iban_len")).item()
            assert iban_min_len <= non_registry_min_len and non_registry_max_len <= iban_max_len, (
                f"non-registry iban_len range [{non_registry_min_len}, {non_registry_max_len}] "
                f"falls outside official [{iban_min_len}, {iban_max_len}]"
            )

    rs_code = """// Auto-generated from iban_validation_preprocess/pre_process_registry.py, do not edit manually
use crate::CharClass::{{A, C, N}};
use crate::IbanFields;

/// Version of the SWIFT IBAN registry the country data comes from.
pub const REGISTRY_VERSION: u32 = {};

pub const IBAN_MIN_LEN: u8 = {};
pub const IBAN_MAX_LEN: u8 = {};

""".format(registry_version(inputfile), iban_min_len, iban_max_len)

    official_rows = list(pre_df.iter_rows(named=True))
    official_array, official_assertions = generate_iban_fields_array(
        official_rows, "IBAN_DEFINITIONS"
    )
    rs_code += official_array

    rs_code += """
// Compile-time check: each structure has the length given by the registry.
const _: () = {
"""
    rs_code += "\n".join(official_assertions)
    rs_code += """
};
"""

    # Always generated, possibly empty, so the library code does not depend on it.
    non_registry_rows = (
        list(non_registry_df.iter_rows(named=True)) if non_registry_df is not None else []
    )
    non_registry_array, non_registry_assertions = generate_iban_fields_array(
        non_registry_rows, "NON_REGISTRY_IBAN_DEFINITIONS"
    )
    countries_entries = ",\n    ".join(
        '*b"{}{}"'.format(chr(row["ctry_cd"][0]), chr(row["ctry_cd"][1]))
        for row in non_registry_rows
    )
    rs_code += """
/// Two-letter codes of the opt-in, non-registry countries, in the same order as
/// `NON_REGISTRY_IBAN_DEFINITIONS`.
#[cfg(feature = "non_registry")]
pub const NON_REGISTRY_COUNTRIES: &[[u8; 2]] = &[
    {}
];

#[cfg(feature = "non_registry")]
""".format(countries_entries)
    rs_code += non_registry_array
    rs_code += """
#[cfg(not(feature = "non_registry"))]
pub static NON_REGISTRY_IBAN_DEFINITIONS: [IbanFields; 0] = [];

#[cfg(feature = "non_registry")]
const _: () = {
"""
    rs_code += "\n".join(non_registry_assertions)
    rs_code += """
};
"""

    # Write to output file
    with open(output_rust_codegen, "w") as f:
        f.write(rs_code)

    print(f"Rust code written to {output_rust_codegen}")


if __name__ == "__main__":
    inputfile = find_registry_file()
    pre_process_to_rust(inputfile, output_rust_codegen, non_registry_inputfile)
    pre_process_filename(inputfile, output_source_file)
