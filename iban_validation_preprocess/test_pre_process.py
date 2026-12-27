import os

import pre_process_registry as ppr
import pytest


def test_preprocess():
    inputfile = ppr.find_registry_file()
    output_iban_file = "iban_validation_preprocess/test_out.json"

    df = ppr.get_df_from_input(inputfile)

    ctryl = df["ctry_cd"].to_list()

    assert 105 == len(ctryl)

    try:
        os.remove(output_iban_file)
    except OSError:
        pass


def test_find_registry_file(tmp_path):
    with pytest.raises(FileNotFoundError, match="found: none"):
        ppr.find_registry_file(tmp_path)

    (tmp_path / "iban_registry_non_registry.csv").touch()
    (tmp_path / "iban_registry_v103.pdf").touch()
    current = tmp_path / "iban_registry_v103.txt"
    current.touch()
    assert ppr.find_registry_file(tmp_path) == current

    (tmp_path / "iban_registry_v104.txt").touch()
    with pytest.raises(FileNotFoundError, match="v103.txt, iban_registry_v104.txt"):
        ppr.find_registry_file(tmp_path)


def test_registry_version():
    assert ppr.registry_version("some/folder/iban_registry_v103.txt") == 103
    for name in ("iban_registry_v103.pdf", "iban_registry_v103_draft.txt", "other.txt"):
        with pytest.raises(ValueError):
            ppr.registry_version(name)


def test_territories_come_from_the_registry():
    df = ppr.get_df_from_input(ppr.find_registry_file())
    codes = ["".join(map(chr, c)) for c in df["ctry_cd"].to_list()]
    assert len(codes) == len(set(codes))
    by_code = dict(zip(codes, df.drop("ctry_cd").iter_rows(named=True)))

    for country, territories in {
        "FI": "AX",
        "FR": "GF GP MQ RE PF TF YT NC BL MF PM WF",
        "GB": "IM JE GG",
    }.items():
        for code in territories.split():
            expected = dict(by_code[country])
            # The structure ends with country code + check digits.
            expected["iban_struct"] = expected["iban_struct"][:-4] + code + "nn"
            assert by_code[code] == expected


def test_parse_territories():
    assert ppr.parse_territories("N/A") == []
    assert ppr.parse_territories("AX") == ["AX"]
    assert ppr.parse_territories("BL, MF (French part), PM") == ["BL", "MF", "PM"]
    with pytest.raises(ValueError):
        ppr.parse_territories("Azores, Madeira")
