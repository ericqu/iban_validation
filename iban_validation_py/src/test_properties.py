"""Property tests: the functions of the package agree with each other, whatever the input."""

from pathlib import Path

import iban_validation_py as m
from hypothesis import given
from hypothesis import strategies as st

EXAMPLES = [
    line.strip()
    for line in (
        Path(__file__).parents[2] / "iban_validation_rs" / "data" / "IBAN Examples.txt"
    )
    .read_text()
    .splitlines()[1:]
    if line.strip()
]
CODES = {
    m.ERROR_VALID,
    m.ERROR_MISSING_COUNTRY,
    m.ERROR_INVALID_COUNTRY,
    m.ERROR_STRUCTURE_INCORRECT,
    m.ERROR_INVALID_SIZE,
    m.ERROR_MODULO_INCORRECT,
    m.ERROR_INVALID_CHECKSUM,
}


def with_check_digits(iban: str) -> str:
    bban = iban[4:]
    number = int("".join(str(int(c, 36)) for c in bban + iban[:2] + "00"))
    return f"{iban[:2]}{98 - number % 97:02}{bban}"


@st.composite
def altered_ibans(draw):
    """An example with a few characters replaced, often with correct check digits."""
    iban = list(draw(st.sampled_from(EXAMPLES)))
    for _ in range(draw(st.integers(0, 2))):
        position = draw(st.integers(0, len(iban) - 1))
        iban[position] = draw(st.sampled_from("0123456789AZaz ?é"))
    text = "".join(iban)
    if text.isascii() and text.isalnum() and draw(st.booleans()):
        text = with_check_digits(text)
    return text


inputs = st.one_of(altered_ibans(), st.text(max_size=80), st.sampled_from(EXAMPLES))


@given(inputs, st.booleans())
def test_all_functions_agree(text, allow):
    valid = m.validate_iban(text, allow_non_registry=allow)
    code = m.validate_iban_error_code(text, allow_non_registry=allow)
    assert code in CODES
    assert valid is (code == m.ERROR_VALID)

    with_error, message = m.validate_iban_with_error(text, allow_non_registry=allow)
    assert with_error is valid
    assert (message == "") is valid

    iban = m.IbanValidation(text, allow_non_registry=allow)
    assert iban.stored_iban == (text if valid else None)
    if valid:
        assert with_check_digits(text) == text
        assert iban.is_non_registry is (text[:2] in m.NON_REGISTRY_COUNTRIES)
        for part in (iban.iban_bank_id, iban.iban_branch_id):
            assert part is None or (part and part in text[4:])
    else:
        assert iban.iban_bank_id is iban.iban_branch_id is iban.is_non_registry is None


@given(inputs, st.booleans())
def test_print_functions_ignore_spaces(text, allow):
    code = m.validate_print_iban_error_code(text, allow_non_registry=allow)
    assert code in CODES
    valid = m.validate_print_iban(text, allow_non_registry=allow)
    assert valid is (code == m.ERROR_VALID)
    assert m.validate_print_iban_with_error(text, allow_non_registry=allow)[0] is valid

    if len(text.encode()) <= 65:
        strict = m.validate_iban_error_code(
            text.replace(" ", ""), allow_non_registry=allow
        )
        # The two may report different errors, but not for these codes.
        for same in (m.ERROR_VALID, m.ERROR_MODULO_INCORRECT):
            assert (code == same) is (strict == same)
