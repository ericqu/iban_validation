"""Property tests: the expressions agree with each other, whatever the column."""

from pathlib import Path

import polars as pl
from hypothesis import given
from hypothesis import strategies as st
from iban_validation_polars import (
    country_status,
    format_iban,
    is_valid_iban,
    process_ibans,
    process_ibans_struct,
)

EXAMPLES = (
    pl.read_csv(
        Path(__file__).parents[2] / "iban_validation_rs" / "data" / "IBAN Examples.txt"
    )
    .to_series()
    .to_list()
)
NON_REGISTRY = ["AO49012345678901234567890", "MA36012345678901234567890123"]


@st.composite
def altered_ibans(draw):
    iban = draw(st.sampled_from(EXAMPLES + NON_REGISTRY))
    position = draw(st.integers(0, len(iban) - 1))
    return iban[:position] + draw(st.sampled_from("09AZaz é,")) + iban[position + 1 :]


columns = st.lists(
    st.one_of(
        st.none(),
        st.sampled_from(EXAMPLES + NON_REGISTRY),
        altered_ibans(),
        st.text(max_size=40),
    ),
    max_size=20,
)


@given(columns)
def test_expressions_agree(values):
    df = pl.DataFrame({"iban": values}, schema={"iban": pl.String})
    out = df.select(
        "iban",
        status=country_status("iban"),
        text=process_ibans("iban"),
        text_all=process_ibans("iban", allow_non_registry=True),
        fields=process_ibans_struct("iban"),
        fields_all=process_ibans_struct("iban", allow_non_registry=True),
    )
    assert out.height == len(values)

    for row in out.iter_rows(named=True):
        iban, status = row["iban"], row["status"]
        assert (status is None) is (iban is None)
        for text, fields, accepted in (
            (row["text"], row["fields"], ("registry",)),
            (row["text_all"], row["fields_all"], ("registry", "non_registry")),
        ):
            if status in accepted:
                assert fields["valid_iban"] == iban
                parts = [fields["bank_id"], fields["branch_id"]]
                assert all(part is None or part in iban[4:] for part in parts)
                assert text == ",".join([iban, *(part or "" for part in parts)])
            else:
                assert set(fields.values()) == {None}
                assert text == (None if iban is None else "")


@given(columns, st.booleans(), st.booleans())
def test_separators_are_the_same_as_removing_them(values, allow_dashes, allow_non_registry):
    separators = "[ -]" if allow_dashes else " "
    print_format = {"print_format": not allow_dashes, "allow_dashes": allow_dashes}
    # Longer than 65 characters is refused, separators included.
    values = [v for v in values if v is None or len(v.encode()) <= 65]
    df = pl.DataFrame({"iban": values}, schema={"iban": pl.String})
    compact = df.select(pl.col("iban").str.replace_all(separators, ""))
    countries = {"allow_non_registry": allow_non_registry}
    for function in (process_ibans, process_ibans_struct, is_valid_iban, format_iban):
        out = df.select(function("iban", **print_format, **countries))
        assert out.equals(compact.select(function("iban", **countries))), function
    out = df.select(country_status("iban", **print_format))
    assert out.equals(compact.select(country_status("iban")))
    # Formatting, then reading the result back, changes nothing.
    formatted = df.select(format_iban("iban", **print_format, **countries))
    assert formatted.equals(formatted.select(format_iban("iban", print_format=True, **countries)))
