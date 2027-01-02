#!/usr/bin/env python3
"""Build corpus.csv and registry.csv from the SWIFT IBAN registry PDF.

    python generate.py ../iban_validation_preprocess/iban_registry_v103.pdf

Needs: pypdf. Nothing is taken from any IBAN library: structures and identifier
positions come from the PDF, and the mod-97 arithmetic is written out below.
"""
import csv
import random
import re
import sys
from pathlib import Path

from pypdf import PdfReader

D, U, L = "0123456789", "ABCDEFGHIJKLMNOPQRSTUVWXYZ", "abcdefghijklmnopqrstuvwxyz"
ALLOWED = {"n": D, "a": U, "c": D + U}   # upper-case forms; lower case is tested separately
SYMBOLS = "-./@_:"
OTHER_DIGITS = "\u0663\uff13"            # Arabic-Indic and full-width 3
TERRITORIES = {"FI": "AX", "GB": "GG IM JE", "FR": "BL GF GP MF MQ NC PF PM RE TF WF YT"}
NO_IBAN = "US CA AU JP CN IN ZZ XX".split()


def number(s):
    return int("".join(str(int(c, 36)) for c in s[4:] + s[:4]))


def with_check_digits(cc, bban):
    return f"{cc}{98 - number(cc + '00' + bban) % 97:02d}{bban}"


def read_registry(path):
    text = "\n".join(p.extract_text() for p in PdfReader(path).pages)
    version = re.search(r"Release (\d+)", text)
    reg = {}
    pattern = r"IBAN prefix country code \(ISO 3166\)\s+([A-Z]{2})(.*?)IBAN print format example"
    for m in re.finditer(pattern, text, re.S):
        cc, block = m[1], m[2]
        spec = re.search(r"BBAN structure\s+(.*?)\s*BBAN length\s+(\d+)", block, re.S)
        structure = "".join(k * int(n) for n, k in re.findall(r"(\d+)!([nac])", spec[1]))

        def position(kind):
            p = re.search(kind + r" identifier position within the BBAN\s+(\d+)-(\d+)", block)
            return (int(p[1]), int(p[2])) if p else None

        example = re.search(r"IBAN electronic format example\s+([0-9A-Za-z ]+)", block)
        example = "".join(example[1].split())
        # Fail loudly if the PDF layout changed and something was misread.
        assert len(structure) == int(spec[2]), f"{cc}: structure and length disagree"
        assert len(example) == len(structure) + 4, f"{cc}: example has the wrong length"
        assert number(example) % 97 == 1, f"{cc}: example fails mod 97"
        assert all(c.upper() in ALLOWED[k] for c, k in zip(example[4:], structure)), f"{cc}: example breaks structure"
        reg[cc] = dict(structure=structure, bank=position("Bank"), branch=position("Branch"), example=example)
    return version[1] if version else "?", reg


def build(reg, rng):
    rows = []

    def bban(st):
        return [rng.choice(ALLOWED[k]) for k in st]

    def add(kind, cc, iban, expected, pos="", allowed="", found=""):
        bank = branch = ""
        if expected == "valid":
            r = reg[cc]
            cut = lambda p: iban[p[0] + 3:p[1] + 4] if p else ""
            bank, branch = cut(r["bank"]), cut(r["branch"])
        rows.append([kind, cc, iban, expected, bank, branch, pos, allowed, found])

    for cc, r in reg.items():
        st = r["structure"]
        add("example", cc, r["example"], "valid")
        for _ in range(50):
            add("random valid", cc, with_check_digits(cc, "".join(bban(st))), "valid")

        # Every position, every class of character. Check digits are always
        # recomputed, so only a structure check can reject the wrong ones.
        for i, k in enumerate(st):
            for found, chars in (("digit", D), ("upper", U), ("lower", L), ("symbol", SYMBOLS), ("other digit", OTHER_DIGITS)):
                for _ in range(2 if found in ("digit", "upper") else 1):
                    b = bban(st)
                    b[i] = rng.choice(chars)
                    b = "".join(b)
                    if found == "symbol":
                        s = with_check_digits(cc, b.replace(b[i], "0"))
                        s = s[:4] + b            # mod 97 is undefined for symbols
                    else:
                        s = with_check_digits(cc, b)
                    if found == "lower" and k == "c":
                        kind, expected = "lower case where c allows it", "valid"
                    elif b[i] in ALLOWED[k]:
                        kind, expected = "allowed character", "valid"
                    else:
                        kind = {"digit": "digit where only a letter is allowed",
                                "upper": "letter where only a digit is allowed",
                                "lower": "lower case where not allowed",
                                "symbol": "symbol", "other digit": "non-ASCII digit"}[found]
                        expected = "invalid"
                    add(kind, cc, s, expected, i + 1, k, found)

        for _ in range(10):
            b = "".join(bban(st))
            add("one character short", cc, with_check_digits(cc, b[:-1]), "invalid")
            add("one character long", cc, with_check_digits(cc, b + rng.choice(D)), "invalid")
        made = 0
        while made < 25:
            s = with_check_digits(cc, "".join(bban(st)))
            i = rng.randrange(2, len(s))
            s = s[:i] + rng.choice(D if s[i].isdigit() else U) + s[i + 1:]
            if number(s) % 97 != 1:
                add("wrong check digits", cc, s, "invalid")
                made += 1
        # 00, 01 and 99 satisfy mod 97 when 97, 98 or 02 is right, but the
        # standard calculation (98 - remainder) never produces them: "the check digits
        # can only be in the range [02..98]" (ISO 13616-1:2020, note in 6.3).
        made = 0
        while made < 5:
            s = with_check_digits(cc, "".join(bban(st)))
            alias = {"97": "00", "98": "01", "02": "99"}.get(s[2:4])
            if alias:
                add("forbidden check digits", cc, cc + alias + s[4:], "invalid")
                made += 1

    for cc in NO_IBAN:
        for _ in range(10):
            add("country without IBAN", cc, with_check_digits(cc, "".join(bban("n" * 18))), "invalid")
    for parent, codes in TERRITORIES.items():
        for cc in codes.split():
            for _ in range(10):
                add("territory prefix", cc, with_check_digits(cc, "".join(bban(reg[parent]["structure"]))), "disputed")
    # Last, so that adding this did not change the rows above. Most real IBANs have
    # digits where letters are also allowed, which is the fast case for some libraries.
    for cc, r in reg.items():
        for _ in range(50):
            b = "".join(rng.choice(U if k == "a" else D) for k in r["structure"])
            add("valid with digits where possible", cc, with_check_digits(cc, b), "valid")
    return rows


def write(pdf, folder):
    """Writes registry.csv and corpus.csv in this folder, and says what is in them."""
    version, reg = read_registry(pdf)
    rows = build(reg, random.Random(13616))
    with open(Path(folder) / "registry.csv", "w", newline="", encoding="utf-8") as f:
        w = csv.writer(f, lineterminator="\n")
        w.writerow("country structure bank_position branch_position example".split())
        for cc, r in reg.items():
            span = lambda p: f"{p[0]}-{p[1]}" if p else ""
            w.writerow([cc, r["structure"], span(r["bank"]), span(r["branch"]), r["example"]])
    with open(Path(folder) / "corpus.csv", "w", newline="", encoding="utf-8") as f:
        w = csv.writer(f, lineterminator="\n")
        w.writerow("kind country iban expected bank branch position allowed found".split())
        w.writerows(rows)
    return f"registry release {version}: {len(reg)} countries, {len(rows)} test IBANs"


if __name__ == "__main__":
    if len(sys.argv) != 2:
        sys.exit(__doc__)
    print(write(sys.argv[1], Path(__file__).resolve().parent))
