"""Past versions of the registry are in previous_data/, so real updates are replayed here."""
import re
import shutil
from pathlib import Path

import pre_process_registry as ppr
import pytest
import update_registry as ur

FOLDER = ur.ROOT / "iban_validation_preprocess"
PREVIOUS = FOLDER / "previous_data"


def txt(version: int) -> Path:
    return PREVIOUS / f"iban_registry_v{version}.txt"


def test_the_two_files_agree_and_the_corpus_is_up_to_date(tmp_path):
    current = ppr.find_registry_file()
    pdf = current.with_suffix(".pdf")
    assert ur.cross_check(ur.read_txt(current), ur.generate.read_registry(pdf)[1]) == []

    ur.generate.write(pdf, tmp_path)
    for name in ("registry.csv", "corpus.csv"):
        expected = (ur.ROOT / "conformance" / name).read_bytes().replace(b"\r\n", b"\n")
        assert (tmp_path / name).read_bytes() == expected, f"{name}: run conformance/generate.py"


def test_cross_check_finds_the_errors_of_version_99():
    _, pdf = ur.generate.read_registry(PREVIOUS / "iban_registry_v99.pdf")
    assert ur.cross_check(ur.read_txt(txt(99)), pdf) == [
        "AL: the branch is (4, 8) in the text file, (4, 7) in the PDF",
        "JO: the branch is (5, 8) in the text file, None in the PDF",
    ]


def test_cross_check_finds_missing_countries_and_territories():
    _, pdf = ur.generate.read_registry(PREVIOUS / "iban_registry_v102.pdf")
    countries = ur.read_txt(txt(102))
    countries["QQ"] = countries["DE"]
    del countries["AX"], countries["BE"]
    problems = ur.cross_check(countries, pdf)
    assert [p[:2] for p in problems] == ["AX", "BE", "QQ"]
    assert "add it to TERRITORIES" in problems[2]


@pytest.mark.parametrize(
    "old, new, expected",
    [
        (
            99,
            100,
            [
                "`JO`: bank identifier at BBAN positions 1-4, instead of at BBAN positions 5-8.",
                "`PL`: bank identifier at BBAN positions 1-8, instead of none.",
                "`PL`: branch identifier none, instead of at BBAN positions 1-8.",
            ],
        ),
        (100, 101, ["`PT`: branch identifier none, instead of at BBAN positions 5-8."]),
        (101, 102, []),
    ],
)
def test_changes_of_past_versions(old, new, expected):
    assert ur.changes(ur.read_txt(txt(old)), ur.read_txt(txt(new))) == expected


def test_changes_say_when_saved_ibans_are_refused():
    def change(old, new):
        make = lambda s: {"XX": ur.Country(s, None, None)} if s else {}
        (line,) = ur.changes(make(old), make(new))
        return line

    refused = "now refused, saved ones included"
    assert change("nnnn", "cnnc").endswith("It accepts more IBANs, and all those accepted before.")
    assert "positions 1 (n to c), 4 (n to c)." in change("nnnn", "cnnc")
    assert "positions 1-2 (c to n), 4 (n to a)." in change("ccnn", "nnna")
    assert refused in change("ccnn", "nnnn")
    assert refused in change("nnnn", "annn")
    assert "length changed from 8 to 9" in change("nnnn", "nnnnn")
    assert refused in change("nnnn", "nnnnn")
    assert refused in change("nnnn", "")
    assert change("", "nnnn") == "`XX`: new, its IBANs are now accepted."


def test_update_version_table():
    table = "| 0.1.30 and later | 103 |\n| 0.1.28 to 0.1.29 | 102 |\n"
    assert ur.update_version_table(table, "1.1.0", "1.0.2", 104) == (
        "| 1.1.0 and later | 104 |\n| 0.1.30 to 1.0.2 | 103 |\n| 0.1.28 to 0.1.29 | 102 |\n"
    )
    assert "| 0.1.30 | 103 |" in ur.update_version_table(table, "0.1.31", "0.1.30", 104)
    assert ur.update_version_table(table, "0.1.30", "0.1.30", 103) == table
    with pytest.raises(ValueError, match="change the version in Cargo.toml"):
        ur.update_version_table(table, "0.1.35", "0.1.35", 104)
    with pytest.raises(ValueError, match="found 0"):
        ur.update_version_table("", "1.1.0", "1.0.2", 104)


@pytest.fixture
def project_102(tmp_path):
    """The files that an update needs or writes, as if the registry were still version 102."""
    root = tmp_path / "project"
    folder = root / FOLDER.name
    for directory in (folder, root / "conformance", root / "iban_validation_rs/src"):
        directory.mkdir(parents=True)
    (root / "iban_validation_rs/data").mkdir()
    shutil.copy(FOLDER / "iban_registry_non_registry.csv", folder)
    for suffix in (".txt", ".pdf"):
        shutil.copy(txt(102).with_suffix(suffix), folder)
    (root / "Cargo.toml").write_text('[workspace.package]\nversion = "0.1.30"\n')
    (root / "README.md").write_text("é\n\n| 0.1.28 and later | 102 |\n", encoding="utf-8")
    return root


def files(root: Path) -> dict[str, bytes]:
    return {str(p.relative_to(root)): p.read_bytes() for p in root.rglob("*") if p.is_file()}


def test_replay_the_update_to_103(project_102, tmp_path):
    # Downloaded under other names. Since 103, these are in previous_data/ or next to this file.
    source = next(f.parent for f in FOLDER.rglob("iban_registry_v103.txt"))
    shutil.copy(source / "iban_registry_v103.pdf", tmp_path / "iban-registry (1).pdf")
    shutil.copy(source / "iban_registry_v103.txt", tmp_path / "new.txt")

    changed = ur.update(
        tmp_path / "iban-registry (1).pdf", tmp_path / "new.txt", "0.1.29", project_102
    )

    assert changed == [
        "`BR`: characters allowed changed at BBAN positions 1-8 (n to c), 24 (a to c). "
        "It accepts more IBANs, and all those accepted before."
    ]
    folder = project_102 / FOLDER.name
    assert ppr.find_registry_file(folder).name == "iban_registry_v103.txt"
    assert (folder / "iban_registry_v103.pdf").exists()
    assert sorted(p.name for p in (folder / "previous_data").iterdir()) == [
        "iban_registry_v102.pdf",
        "iban_registry_v102.txt",
    ]
    assert (project_102 / "README.md").read_text(encoding="utf-8") == (
        "é\n\n| 0.1.30 and later | 103 |\n| 0.1.28 to 0.1.29 | 102 |\n"
    )
    source_file = project_102 / "iban_validation_rs/data/iban_sourcefile.txt"
    assert source_file.read_text() == "iban_registry_v103.txt"
    rust = (project_102 / ppr.output_rust_codegen).read_text()
    assert re.search(r"REGISTRY_VERSION: u32 = 103;", rust)
    assert (project_102 / "conformance/corpus.csv").stat().st_size > 1_000_000


def test_nothing_is_written_when_the_files_cannot_be_used(project_102):
    before = files(project_102)
    pdf_103 = next(FOLDER.rglob("iban_registry_v103.pdf"))
    for pdf, text, message in [
        (txt(102).with_suffix(".pdf"), txt(102), "already has iban_registry_v102.txt"),
        (pdf_103, txt(102), "BR: the structure is"),
    ]:
        with pytest.raises(ValueError, match=message):
            ur.update(pdf, text, "0.1.29", project_102)
        assert files(project_102) == before

    with open(project_102 / FOLDER.name / "iban_registry_non_registry.csv", "a") as f:
        f.write("FR,France,27,1-5,6-10,FR2!n5!n5!n11!c2!n,true,FR1420041010050500013M02606,test\n")
    before = files(project_102)
    with pytest.raises(ValueError, match="FR is now in the registry"):
        ur.update(pdf_103, pdf_103.with_suffix(".txt"), "0.1.29", project_102)
    assert files(project_102) == before
