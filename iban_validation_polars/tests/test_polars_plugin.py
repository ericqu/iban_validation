from pathlib import Path

import polars as pl
import pytest
from polars.testing import assert_frame_equal
from iban_validation_polars import (
    country_status,
    format_iban,
    is_valid_iban,
    process_ibans,
    process_ibans_struct,
)

EXAMPLES = Path(__file__).parents[2] / "iban_validation_rs" / "data" / "IBAN Examples.txt"


@pytest.fixture(scope="module")
def csvfile(tmp_path_factory):
    """100,000 valid IBANs, so that polars splits the column into several pieces."""
    path = tmp_path_factory.mktemp("data") / "test_file.csv"
    pl.read_csv(EXAMPLES).sample(100_000, with_replacement=True, seed=1).write_csv(path)
    return path


def test_plugin():
    df = pl.DataFrame(
        {
            "ibans": [
                "AT611904300234573201",
                "CY17002001280000001200527600",
                "Test to fail",
                "",
            ]
        }
    )

    res = (
        df.with_columns(
            validated=process_ibans("ibans")
            .str.split_exact(",", 2)
            .struct.rename_fields(["valid_ibans", "bank_id", "branch_id"])
        )
        .unnest("validated")
        .sort(by="ibans", descending=True)
    )

    print(res)

    target_df = pl.DataFrame(
        {
            "ibans": [
                "Test to fail",
                "CY17002001280000001200527600",
                "AT611904300234573201",
                "",
            ],
            "valid_ibans": [
                "",
                "CY17002001280000001200527600",
                "AT611904300234573201",
                "",
            ],
            "bank_id": [None, "002", "19043", None],
            "branch_id": [None, "00128", "", None],
        }
    )
    print(target_df)
    assert_frame_equal(res, target_df)


def test_non_registry_default_rejected():
    df = pl.DataFrame({"ibans": ["AO49012345678901234567890"]})
    res = df.with_columns(
        valid_iban=process_ibans("ibans").str.split_exact(",", 2).struct.field("field_0")
    )
    assert res["valid_iban"].to_list() == [""]


def test_non_registry_opt_in_accepted():
    df = pl.DataFrame(
        {"ibans": ["GW68012345678901234567890", "MA36012345678901234567890123"]}
    )
    res = (
        df.with_columns(
            validated=process_ibans("ibans", allow_non_registry=True)
            .str.split_exact(",", 2)
            .struct.rename_fields(["valid_ibans", "bank_id", "branch_id"])
        )
        .unnest("validated")
    )
    assert res["valid_ibans"].to_list() == df["ibans"].to_list()
    # GW has no bank/branch position data, so those fields are empty (not null)
    assert res["bank_id"].to_list() == ["", "012"]
    assert res["branch_id"].to_list() == ["", "345"]


def test_country_status_classification():
    df = pl.DataFrame(
        {
            "ibans": [
                "AT611904300234573201",  # registry
                "AO49012345678901234567890",  # non_registry
                "Test to fail",  # invalid
            ]
        }
    )
    res = df.with_columns(status=country_status("ibans"))
    assert res["status"].to_list() == ["registry", "non_registry", "invalid"]


def test_ipl_enrich_df_polars(csvfile):
    df = (
        pl.scan_csv(csvfile)
        .with_columns(
            iban_infos=process_ibans("IBAN Examples")
            .str.split_exact(",", 2)
            .struct.rename_fields(["valid_ibans", "bank_id", "branch_id"])
        )
        .unnest("iban_infos")
        .collect(engine="streaming")
    )

    assert df.height == 100_000
    assert df["valid_ibans"].to_list() == df["IBAN Examples"].to_list()


@pytest.mark.parametrize("expression", [process_ibans, process_ibans_struct, country_status])
@pytest.mark.parametrize(
    "dtype",
    [
        pl.Categorical,
        pl.Enum(["AT611904300234573201"]),
        pl.Struct,
        pl.Decimal(10, 2),
        pl.Int64,
    ],
)
def test_unsupported_column_type_raises(expression, dtype):
    """These used to abort the whole Python process instead of raising."""
    iban = "AT611904300234573201"
    if dtype == pl.Struct:
        df = pl.DataFrame({"col": [{"iban": iban}]})
    elif dtype in (pl.Decimal, pl.Int64):
        df = pl.DataFrame({"col": [1]}).with_columns(pl.col("col").cast(dtype))
    else:
        df = pl.DataFrame({"col": [iban]}, schema={"col": dtype})

    with pytest.raises(pl.exceptions.ComputeError):
        df.select(expression("col"))
    with pytest.raises(pl.exceptions.ComputeError):
        df.lazy().select(expression("col")).collect_schema()

    # Only the column given to the plugin matters.
    res = df.with_columns(iban=pl.lit(iban)).select(expression("iban"))
    assert res.item() not in ("", None)


STRUCT = pl.Struct({"valid_iban": pl.String, "bank_id": pl.String, "branch_id": pl.String})


def test_struct():
    df = pl.DataFrame(
        {
            "ibans": [
                "CY17002001280000001200527600",
                "AT611904300234573201",  # no branch
                "GW68012345678901234567890",  # non-registry, no bank nor branch
                "Test to fail",
                "",
                None,
            ]
        }
    )
    gw = df["ibans"][2]
    for allowed, expected in ((False, None), (True, gw)):
        expr = process_ibans_struct("ibans", allow_non_registry=allowed)
        assert df.lazy().select(expr).collect_schema() == {"ibans": STRUCT}
        assert_frame_equal(
            df.select(expr).unnest("ibans"),
            pl.DataFrame(
                {
                    "valid_iban": [df["ibans"][0], df["ibans"][1], expected, None, None, None],
                    "bank_id": ["002", "19043", None, None, None, None],
                    "branch_id": ["00128", None, None, None, None, None],
                }
            ),
        )


def test_struct_on_empty_and_all_null_columns():
    for values in ([], [None, None]):
        df = pl.DataFrame({"ibans": values}, schema={"ibans": pl.String})
        res = df.select(process_ibans_struct("ibans"))
        assert res.schema == {"ibans": STRUCT}
        assert res.unnest("ibans").rows() == [(None, None, None)] * len(values)


@pytest.mark.parametrize("engine", ["in-memory", "streaming"])
def test_struct_agrees_with_string(engine, csvfile):
    """Same content as splitting `process_ibans`, where a missing value is an empty string."""
    col = pl.col("IBAN Examples")
    # One row in 7 is made invalid, one in 11 null.
    ibans = (
        pl.scan_csv(csvfile)
        .with_row_index()
        .select(
            ibans=pl.when(pl.col("index") % 11 == 0)
            .then(None)
            .when(pl.col("index") % 7 == 0)
            .then(col + "0")
            .otherwise(col)
        )
    )
    split = (
        process_ibans("ibans")
        .str.split_exact(",", 2)
        .struct.rename_fields(["valid_iban", "bank_id", "branch_id"])
    )
    res = ibans.select(process_ibans_struct("ibans")).unnest("ibans").collect(engine=engine)
    expected = (
        ibans.select(ibans=split)
        .unnest("ibans")
        .with_columns(pl.all().replace("", None))
        .collect(engine=engine)
    )
    assert_frame_equal(res, expected)
    assert 0 < res["valid_iban"].null_count() < res.height


def test_categorical_works_once_cast():
    df = pl.DataFrame({"col": ["AT611904300234573201"]}, schema={"col": pl.Categorical})
    res = df.select(process_ibans(pl.col("col").cast(pl.String)))
    assert res.item() == "AT611904300234573201,19043,"


def test_is_valid_iban():
    values = ["AT611904300234573201", "AT611904300234573202", "", None, "Test to fail"]
    df = pl.DataFrame({"ibans": values})
    res = df.select(is_valid_iban("ibans"))["ibans"]
    assert res.dtype == pl.Boolean
    assert res.to_list() == [True, False, False, None, False]
    # A lazy query knows the type without running
    assert df.lazy().select(is_valid_iban("ibans")).collect_schema()["ibans"] == pl.Boolean


def test_is_valid_iban_non_registry():
    df = pl.DataFrame({"ibans": ["AO49012345678901234567890"]})
    assert df.select(is_valid_iban("ibans")).item() is False
    assert df.select(is_valid_iban("ibans", allow_non_registry=True)).item() is True


def test_struct_on_sliced_and_chunked_column():
    """The valid IBANs share the text of the input, so its slices and pieces must not matter."""
    valid, wrong = "AT611904300234573201", "AT611904300234573202"
    part = pl.Series("ibans", [wrong, valid, None, "", valid, wrong])
    column = pl.concat([part.slice(1, 4), part.slice(3), part.slice(0, 2)], rechunk=False)
    assert column.n_chunks() == 3
    res = pl.DataFrame({"ibans": column}).select(process_ibans_struct("ibans")).unnest("ibans")
    expected = [value if value == valid else None for value in column]
    assert res["valid_iban"].to_list() == expected
    assert res["bank_id"].to_list() == [value and "19043" for value in expected]


MA = "MA64011519000001205000534921"
DE_PRINT = "DE44 5001 0517 5407 3249 31"


@pytest.mark.parametrize(
    "options, accepted",
    [
        ({}, [True, False, False, False, None]),
        ({"print_format": True}, [True, True, False, False, None]),
        ({"allow_dashes": True}, [True, True, True, False, None]),
        ({"allow_dashes": True, "allow_non_registry": True}, [True] * 4 + [None]),
    ],
)
def test_print_format_and_dashes(options, accepted):
    """Every expression accepts the same IBANs, and returns them without the separators."""
    gb, de, ma = "GB29NWBK60161331926819", DE_PRINT.replace(" ", ""), MA
    df = pl.DataFrame({"i": [gb, DE_PRINT, DE_PRINT.replace(" ", "-"), f"{ma[:4]}-{ma[4:]}", None]})
    status_options = {k: v for k, v in options.items() if k != "allow_non_registry"}
    out = df.select(
        valid=is_valid_iban("i", **options),
        fields=process_ibans_struct("i", **options),
        text=process_ibans("i", **options),
        print=format_iban("i", **options),
        status=country_status("i", **status_options),
    )
    assert out["valid"].to_list() == accepted

    def keep(values, otherwise=None):
        return [v if ok else otherwise for v, ok in zip(values, accepted)]

    assert out["fields"].struct.unnest().to_dict(as_series=False) == {
        "valid_iban": keep([gb, de, de, ma, None]),
        "bank_id": keep(["NWBK", "50010517", "50010517", "011", None]),
        "branch_id": keep(["601613", None, None, "519", None]),
    }
    text = keep([f"{gb},NWBK,601613", f"{de},50010517,", f"{de},50010517,", f"{ma},011,519"], "")
    assert out["text"].to_list() == [*text, None]
    assert out["print"].to_list() == keep(
        ["GB29 NWBK 6016 1331 9268 19", DE_PRINT, DE_PRINT, "MA64 0115 1900 0001 2050 0053 4921", None]
    )
    # country_status always knows the non-registry countries.
    statuses = ["registry"] * 3 + ["non_registry"]
    known = [*accepted[:3], options.get("allow_dashes", False)]
    assert out["status"].to_list() == [
        *(s if ok else "invalid" for s, ok in zip(statuses, known)),
        None,
    ]


def test_print_format_on_sliced_and_chunked_column():
    column = pl.Series("i", ["bad", DE_PRINT, None]).append(pl.Series("i", [DE_PRINT, "x"]))
    df = column[1:4].to_frame()
    out = df.select(process_ibans_struct("i", print_format=True)).unnest("i")
    de = DE_PRINT.replace(" ", "")
    assert out["valid_iban"].to_list() == [de, None, de]
    assert out["bank_id"].to_list() == ["50010517", None, "50010517"]
    empty = pl.DataFrame({"i": []}, schema={"i": pl.String})
    assert empty.select(format_iban("i")).schema == {"i": pl.String}
    assert empty.select(process_ibans_struct("i", allow_dashes=True)).height == 0
