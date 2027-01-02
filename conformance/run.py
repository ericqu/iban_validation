#!/usr/bin/env python3
"""Score IBAN libraries against corpus.csv and write results.md.

    python run.py

Libraries that are not installed are skipped. To add one, write a function that
takes an IBAN and returns (accepted, bank, branch), with None for identifiers
the library does not offer, and add it to LIBRARIES.
"""
import csv
import subprocess
from collections import Counter, defaultdict
from pathlib import Path

HERE = Path(__file__).resolve().parent
CORPUS = list(csv.DictReader(open(HERE / "corpus.csv", encoding="utf-8", newline="")))
REGISTRY = {r["country"]: r for r in csv.DictReader(open(HERE / "registry.csv", encoding="utf-8", newline=""))}
LIBRARIES = {}


def library(name):
    def register(factory):
        try:
            LIBRARIES[name] = factory()
        except ImportError:
            print(f"skipped {name}: not installed")
        return factory
    return register


@library("iban_validation")
def _():
    import iban_validation_py as iv

    def check(s):
        x = iv.IbanValidation(s)
        return iv.validate_iban(s), x.iban_bank_id or "", x.iban_branch_id or ""
    return check


@library("schwifty")
def _():
    from schwifty import IBAN
    from schwifty.exceptions import SchwiftyException

    def check(s):
        try:
            x = IBAN(s)
        except SchwiftyException:
            return False, "", ""
        return True, x.bank_code or "", x.branch_code or ""
    return check


@library("python-stdnum")   # national checks off, to compare with the registry only
def _():
    from stdnum import iban
    from stdnum.exceptions import ValidationError

    def check(s):
        try:
            iban.validate(s, check_country=False)
            return True, None, None
        except ValidationError:
            return False, None, None
    return check


def external(names, command, cwd):
    """A runner reads one IBAN per line and prints one JSON list per IBAN."""
    import json
    try:
        out = subprocess.run(command, cwd=cwd, input="\n".join(r["iban"] for r in CORPUS),
                             capture_output=True, text=True, encoding="utf-8", check=True).stdout
    except (OSError, subprocess.CalledProcessError) as e:
        print(f"skipped {', '.join(names)}: {getattr(e, 'stderr', '') or e}".strip()[:400])
        return
    lines = [json.loads(x) for x in out.splitlines()]
    assert len(lines) == len(CORPUS), "runner lost lines"
    for n, name in enumerate(names):
        LIBRARIES[name] = {r["iban"]: line[n] for r, line in zip(CORPUS, lines)}.__getitem__


external(["iban_check", "iban_validate", "iban (Rust)"], ["cargo", "run", "-q", "--release"], HERE / "runners/rust")
external(["ibantools", "iban.js"], ["node", "runner.cjs"], HERE / "runners/js")


def score(check):
    wrong, total, where = Counter(), Counter(), defaultdict(set)
    loose = defaultdict(set)   # (country, allowed, found) -> positions where a forbidden character got through
    accepts_valid, crashes, ids, territories, has_ids = set(), Counter(), defaultdict(set), set(), False
    for r in CORPUS:
        kind, cc = r["kind"], r["country"]
        try:
            ok, bank, branch = check(r["iban"])
        except Exception as e:   # an exception that is not the library's own "invalid"
            crashes[f"{type(e).__name__} on {kind}"] += 1
            ok, bank, branch = False, None, None
        if ok == "crash":
            crashes[f"panic on {kind}"] += 1
            ok = False
        if r["expected"] == "disputed":
            if ok:
                territories.add(cc)
            continue
        total[kind] += 1
        if ok != (r["expected"] == "valid"):
            wrong[kind] += 1
            where[kind].add(cc)
        if ok and r["expected"] == "valid":
            accepts_valid.add(cc)
            if bank is not None and not kind.startswith("lower"):
                has_ids = True
                for name, got in (("bank", bank), ("branch", branch)):
                    if got != r[name]:
                        ids[name].add(cc)
        if ok and r["expected"] == "invalid" and r["found"]:
            loose[cc, r["allowed"], r["found"]].add(int(r["position"]))
    return dict(wrong=wrong, total=total, where=where, crashes=crashes, ids=ids, has_ids=has_ids,
                territories=territories, loose=loose, never=set(REGISTRY) - accepts_valid)


def short(codes):
    return " ".join(sorted(codes)) if len(codes) <= 20 else f"{len(codes)} countries"


def main():
    results = {name: score(check) for name, check in LIBRARIES.items()}
    kinds = list(dict.fromkeys(r["kind"] for r in CORPUS if r["expected"] != "disputed"))
    expected = {r["kind"]: r["expected"] for r in CORPUS}
    out = ["# IBAN library conformance", "",
           f"{len(CORPUS)} test IBANs, {len(REGISTRY)} registry countries. Numbers are wrong answers.", "",
           "| Test | Expected | Cases | " + " | ".join(results) + " |",
           "|---|---|---|" + "---|" * len(results)]
    for k in kinds:
        n = next(iter(results.values()))["total"][k]
        out.append(f"| {k} | {expected[k]} | {n} | " + " | ".join(str(r["wrong"][k]) for r in results.values()) + " |")
    for name, r in results.items():
        out += ["", f"## {name}", ""]
        for k in kinds:
            if r["wrong"][k]:
                out.append(f"- {k}: {r['wrong'][k]} of {r['total'][k]} wrong ({short(r['where'][k])})")
        if not any(r["wrong"].values()):
            out.append("- No wrong answers.")
        if r["never"]:
            out.append(f"- Accepted no valid IBAN at all from: {short(r['never'])}")
        digits = {k: v for k, v in r["loose"].items() if k[2] == "upper" or k[2] == "digit"}
        for (cc, allowed, found), positions in sorted(digits.items()):
            want = {"n": "digits", "a": "letters"}[allowed]
            out.append(f"- {cc}: allows a {'letter' if found == 'upper' else 'digit'} at BBAN positions "
                       f"{' '.join(map(str, sorted(positions)))}, where the registry allows only {want}")
        if r["has_ids"]:
            out.append(f"- Identifiers differ from the registry: bank {short(r['ids']['bank']) or 'none'}; branch {short(r['ids']['branch']) or 'none'}")
        else:
            out.append("- Bank and branch identifiers: not offered or not tested")
        out.append(f"- Territory prefixes accepted: {' '.join(sorted(r['territories'])) or 'none'}")
        if r["crashes"]:
            out.append("- Unexpected exceptions: " + "; ".join(f"{k} ({n})" for k, n in r["crashes"].items()))
    (HERE / "results.md").write_text("\n".join(out) + "\n", encoding="utf-8")
    print("\n".join(out))


if __name__ == "__main__":
    main()
