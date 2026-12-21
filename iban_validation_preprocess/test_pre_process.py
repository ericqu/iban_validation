import os

import pre_process_registry as ppr
import pytest


def test_preprocess():
    inputfile = "iban_validation_preprocess/iban_registry_v103.txt"
    output_iban_file = "iban_validation_preprocess/test_out.json"

    df = ppr.get_df_from_input(inputfile)

    ctryl = df["ctry_cd"].to_list()

    assert 105 == len(ctryl)

    try:
        os.remove(output_iban_file)
    except OSError:
        pass


def test_territories_come_from_the_registry():
    df = ppr.get_df_from_input("iban_validation_preprocess/iban_registry_v103.txt")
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
