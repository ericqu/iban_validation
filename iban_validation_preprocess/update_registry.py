"""Switch the project to a new SWIFT IBAN registry.

    make update_registry PDF=path/to/registry.pdf TXT=path/to/registry.txt

Both files are on https://www.swift.com/standards/data-standards/iban-international-bank-account-number
(the site refuses automated downloads). Change the version in Cargo.toml first.

The two files are checked against each other before anything is written. Then this:
- moves the previous registry to previous_data/ and puts the new one in its place;
- generates the Rust table, and the conformance corpus;
- updates the table "Registry versions" of the README;
- prints what changed for the users, to put in the changelogs.
"""
import argparse
import re
import shutil
import subprocess
import sys
from itertools import groupby
from pathlib import Path
from typing import NamedTuple, Optional

import pre_process_registry as ppr

ROOT = Path(__file__).resolve().parent.parent
sys.path.insert(0, str(ROOT / "conformance"))
import generate  # noqa: E402

Range = Optional[tuple[int, int]]


class Country(NamedTuple):
    """What the library uses. Positions start at 1, within the BBAN, as in the registry."""

    structure: str  # class (n, a or c) of each BBAN position
    bank: Range
    branch: Range


def read_txt(path: Path) -> dict[str, Country]:
    """By country code, territories included, as in the generated Rust table."""
    countries = {}
    for row in ppr.get_df_from_input(path).iter_rows(named=True):
        code = "".join(map(chr, row["ctry_cd"]))
        bank = (row["bank_id_pos_s"], row["bank_id_pos_e"])
        branch = (row["branch_id_pos_s"], row["branch_id_pos_e"])
        countries[code] = Country(
            # The structure ends with the country code and the check digits.
            row["iban_struct"][:-4],
            bank if None not in bank else None,
            branch if None not in branch else None,
        )
    return countries


def cross_check(txt: dict[str, Country], pdf: dict[str, dict]) -> list[str]:
    """What the two files of SWIFT do not agree on. They have disagreed before (Iraq)."""
    territories = {
        code: country
        for country, codes in generate.TERRITORIES.items()
        for code in codes.split()
    }
    expected = {
        code: Country(r["structure"], r["bank"], r["branch"]) for code, r in pdf.items()
    }
    expected |= {code: expected[c] for code, c in territories.items() if c in expected}
    problems = []
    for code in sorted(txt.keys() | expected.keys()):
        if code not in expected:
            problems.append(
                f"{code} is not in the PDF: if it is a territory, add it to TERRITORIES in "
                "conformance/generate.py; otherwise the files are not of the same version"
            )
        elif code not in txt:
            problems.append(f"{code} is in the PDF or in TERRITORIES, but not in the text file")
        else:
            for field, a, b in zip(Country._fields, txt[code], expected[code]):
                if a != b:
                    problems.append(f"{code}: the {field} is {a} in the text file, {b} in the PDF")
    return problems


def still_valid(old: str, new: str) -> bool:
    """Whether every BBAN of the old structure also has the new one."""
    return len(old) == len(new) and all(n in (o, "c") for o, n in zip(old, new))


def describe_range(r: Range) -> str:
    return f"at BBAN positions {r[0]}-{r[1]}" if r else "none"


def describe_classes(old: str, new: str) -> str:
    """'1-8 (n to c), 24 (a to c)', for two structures of the same length."""
    parts = []
    for (a, b), group in groupby(enumerate(zip(old, new), 1), key=lambda item: item[1]):
        positions = [i for i, _ in group]
        if a != b:
            first, last = positions[0], positions[-1]
            where = str(first) if first == last else f"{first}-{last}"
            parts.append(f"{where} ({a} to {b})")
    return ", ".join(parts)


def changes(old: dict[str, Country], new: dict[str, Country]) -> list[str]:
    """What a user of the library can notice, one line of Markdown each."""
    lines = []
    for code in sorted(old.keys() | new.keys()):
        if code not in old:
            lines.append(f"`{code}`: new, its IBANs are now accepted.")
            continue
        if code not in new:
            lines.append(f"`{code}`: removed. **All its IBANs are now refused, saved ones included.**")
            continue
        a, b = old[code], new[code]
        if a.structure != b.structure:
            if len(a.structure) != len(b.structure):
                what = f"length changed from {len(a.structure) + 4} to {len(b.structure) + 4}"
            else:
                classes = describe_classes(a.structure, b.structure)
                what = f"characters allowed changed at BBAN positions {classes}"
            effect = (
                "It accepts more IBANs, and all those accepted before."
                if still_valid(a.structure, b.structure)
                else "**Some IBANs accepted before are now refused, saved ones included.**"
            )
            lines.append(f"`{code}`: {what}. {effect}")
        for name in ("bank", "branch"):
            before, after = getattr(a, name), getattr(b, name)
            if before != after:
                lines.append(
                    f"`{code}`: {name} identifier {describe_range(after)}, "
                    f"instead of {describe_range(before)}."
                )
    return lines


def update_version_table(readme: str, package: str, released: str, registry: int) -> str:
    """Adds the registry to the table "Registry versions": `package` is the version being
    prepared, `released` the last one published."""
    row = re.compile(r"^\| (\S+) and later \| (\d+) \|$", re.M)
    rows = row.findall(readme)
    if len(rows) != 1:
        raise ValueError(f"Expected one row 'x and later' in the README, found {len(rows)}")
    first, previous = rows[0]
    if int(previous) == registry:
        return readme
    if package == released:
        raise ValueError(f"{package} is already released: change the version in Cargo.toml first")
    old_range = released if first == released else f"{first} to {released}"
    return row.sub(
        f"| {package} and later | {registry} |\n| {old_range} | {previous} |", readme
    )


def package_version(root: Path) -> str:
    return re.search(r'^version = "(.+)"$', (root / "Cargo.toml").read_text(encoding="utf-8"), re.M)[1]


def last_release(root: Path) -> str:
    """From the last tag that can be reached from here."""
    command = ["git", "describe", "--tags", "--abbrev=0", "--match", "v*"]
    tag = subprocess.run(command, cwd=root, capture_output=True, text=True, check=True).stdout
    return tag.strip().removeprefix("v")


def update(pdf: Path, txt: Path, released: str, root: Path = ROOT) -> list[str]:
    """Does the whole update and returns what changed. Raises before writing anything if the
    files cannot be used."""
    folder = root / "iban_validation_preprocess"
    non_registry = folder / "iban_registry_non_registry.csv"
    current = ppr.find_registry_file(folder)
    release, pdf_countries = generate.read_registry(pdf)
    if not release.isdigit():
        raise ValueError(f"No release number found in {pdf}")
    version = int(release)
    if version <= ppr.registry_version(current):
        raise ValueError(f"{pdf} is version {version}, and the project already has {current.name}")

    countries = read_txt(txt)
    problems = cross_check(countries, pdf_countries)
    unofficial = ppr.get_non_registry_df_from_input(non_registry)["ctry_cd"].to_list()
    problems += [
        f"{code} is now in the registry: remove it from {non_registry.name}"
        for code in sorted({"".join(map(chr, c)) for c in unofficial} & countries.keys())
    ]
    if problems:
        raise ValueError("Nothing was changed:\n- " + "\n- ".join(problems))
    readme = root / "README.md"
    new_readme = update_version_table(
        readme.read_text(encoding="utf-8"), package_version(root), released, version
    )
    changed = changes(read_txt(current), countries)

    # Copied before the old files are moved, as they may be given from this very folder.
    target = folder / f"iban_registry_v{version}.txt"
    for source, name in ((txt, target), (pdf, target.with_suffix(".pdf"))):
        if source.resolve() != name.resolve():
            shutil.copyfile(source, name)
    previous = folder / "previous_data"
    previous.mkdir(exist_ok=True)
    for old in (current, current.with_suffix(".pdf")):
        if old.exists():
            old.rename(previous / old.name)

    ppr.pre_process_to_rust(target, root / ppr.output_rust_codegen, non_registry)
    ppr.pre_process_filename(target, root / ppr.output_source_file)
    print(generate.write(target.with_suffix(".pdf"), root / "conformance"))
    readme.write_text(new_readme, encoding="utf-8")
    return changed


def path(argument: str) -> Path:
    return Path(argument).expanduser()


def main() -> None:
    parser = argparse.ArgumentParser(
        description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter
    )
    parser.add_argument("--pdf", type=path, required=True)
    parser.add_argument("--txt", type=path, required=True)
    args = parser.parse_args()
    try:
        changed = update(args.pdf, args.txt, last_release(ROOT))
    except (ValueError, AssertionError, OSError) as error:
        sys.exit(f"error: {error}")
    print("\nFor the changelogs:\n")
    print("\n".join(f"- {line}" for line in changed) or "- No change for this library.")


if __name__ == "__main__":
    main()
