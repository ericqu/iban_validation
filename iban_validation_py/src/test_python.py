import iban_validation_py
from iban_validation_py import IbanValidation

print("testing version ", iban_validation_py.__version__)

VALID_IBAN = "AL47212110090000000235698741"
#                   AL47 2121 1009 0000 0002 3569 8741
VALID_IBAN_PRINT = "AL47 2121 1009 0000 0002 3569 8741"

INVALID_IBAN = "AL47212110090000000235658741"
INVALID_IBAN_PRINT = "AL47 2121 1009 0000 0002 3569 741"


def test_validate_iban():
    assert iban_validation_py.validate_iban("AL47212110090000000235698741") is True
    assert iban_validation_py.validate_iban("AL47212110090000000235698741VV") is False
    assert iban_validation_py.validate_iban("AL47212110090000000235658741") is False

    result, message = iban_validation_py.validate_iban_with_error(
        "AL47212110090000000235698741VV"
    )
    assert result is False
    assert (
        message
        == "IBAN Validation failed: The length of the input Iban does not match the length for that country"
    )


def test_validate_print_iban():
    assert iban_validation_py.validate_print_iban(VALID_IBAN_PRINT) is True
    assert iban_validation_py.validate_print_iban(INVALID_IBAN_PRINT) is False
    assert iban_validation_py.validate_print_iban("") is False


def test_print_functions_accept_dashes_only_when_asked():
    m = iban_validation_py
    dashes = VALID_IBAN_PRINT.replace(" ", "-")
    assert m.validate_print_iban(dashes) is False
    assert m.validate_print_iban_with_error(dashes)[0] is False
    assert m.validate_print_iban_error_code(dashes) == m.ERROR_STRUCTURE_INCORRECT
    for text in (dashes, VALID_IBAN_PRINT, VALID_IBAN, "AL47-2121 1009-00000002 3569-8741"):
        assert m.validate_print_iban(text, allow_dashes=True) is True
        assert m.validate_print_iban_with_error(text, allow_dashes=True) == (True, "")
        assert m.validate_print_iban_error_code(text, allow_dashes=True) == m.ERROR_VALID
    assert m.validate_print_iban(INVALID_IBAN_PRINT, allow_dashes=True) is False

    ma = "MA64-0115-1900-0001-2050-0053-4921"
    assert m.validate_print_iban(ma, allow_dashes=True) is False
    assert m.validate_print_iban(ma, allow_dashes=True, allow_non_registry=True) is True


def test_validate_print_iban_with_error():
    result, message = iban_validation_py.validate_print_iban_with_error(
        VALID_IBAN_PRINT
    )
    assert result is True
    assert message == ""

    result, message = iban_validation_py.validate_print_iban_with_error(
        INVALID_IBAN_PRINT
    )
    assert result is False
    assert message.startswith("IBAN Validation failed:")


def test_iban():
    # # Valid IBAN
    iban = IbanValidation("AL47212110090000000235698741")
    assert "AL47212110090000000235698741" == iban.stored_iban
    assert "212" == iban.iban_bank_id
    assert "11009" == iban.iban_branch_id

    # # Invalid IBAN
    invalid_iban = IbanValidation("AL47212110090000000235658741")
    assert invalid_iban.stored_iban is None
    assert invalid_iban.iban_bank_id is None
    assert invalid_iban.iban_branch_id is None

    # # Invalid IBAN
    invalid_iban = IbanValidation("")
    assert invalid_iban.stored_iban is None
    assert invalid_iban.iban_bank_id is None
    assert invalid_iban.iban_branch_id is None

    # # Invalid IBAN
    invalid_iban = IbanValidation(
        "HN88CABF00000000000250005469HN88CABF00000000000250005469"
    )
    assert invalid_iban.stored_iban is None
    assert invalid_iban.iban_bank_id is None
    assert invalid_iban.iban_branch_id is None

    # # Invalid IBAN
    invalid_iban = IbanValidation(
        "HN88ZZZZ00000000000250005469HN88CABF00000000000250005469"
    )
    assert invalid_iban.stored_iban is None
    assert invalid_iban.iban_bank_id is None
    assert invalid_iban.iban_branch_id is None

    iban = IbanValidation("AE070331234567890123456")
    assert "AE070331234567890123456" == iban.stored_iban
    assert "033" == iban.iban_bank_id
    assert iban.iban_branch_id is None

    iban = IbanValidation("AT611904300234573201")
    assert "AT611904300234573201" == iban.stored_iban
    assert "19043" == iban.iban_bank_id
    assert iban.iban_branch_id is None

    iban = IbanValidation("CY17002001280000001200527600")
    assert "CY17002001280000001200527600" == iban.stored_iban
    assert "002" == iban.iban_bank_id
    assert "00128" == iban.iban_branch_id


def test_non_registry_default_rejected():
    non_registry_iban = "AO49012345678901234567890"
    assert iban_validation_py.validate_iban(non_registry_iban) is False
    assert (
        iban_validation_py.validate_iban_error_code(non_registry_iban)
        == iban_validation_py.ERROR_INVALID_COUNTRY
    )

    invalid_iban = IbanValidation(non_registry_iban)
    assert invalid_iban.stored_iban is None
    assert invalid_iban.is_non_registry is None


def test_non_registry_opt_in_accepted():
    non_registry_iban = "AO49012345678901234567890"
    assert (
        iban_validation_py.validate_iban(non_registry_iban, allow_non_registry=True)
        is True
    )
    assert (
        iban_validation_py.validate_iban_error_code(
            non_registry_iban, allow_non_registry=True
        )
        == iban_validation_py.ERROR_VALID
    )

    iban = IbanValidation(non_registry_iban, allow_non_registry=True)
    assert iban.stored_iban == non_registry_iban
    assert iban.is_non_registry is True

    # MA: bank 1-3, branch 4-6 within the BBAN
    ma_iban = IbanValidation("MA64011519000001205000534921", allow_non_registry=True)
    assert ma_iban.iban_bank_id == "011"
    assert ma_iban.iban_branch_id == "519"


def test_non_registry_country_set_membership():
    assert "AO" in iban_validation_py.NON_REGISTRY_COUNTRIES
    assert "MA" in iban_validation_py.NON_REGISTRY_COUNTRIES
    assert "DE" not in iban_validation_py.NON_REGISTRY_COUNTRIES
    assert len(iban_validation_py.NON_REGISTRY_COUNTRIES) == 22


def test_is_non_registry_getter_for_registry_country():
    iban = IbanValidation(VALID_IBAN, allow_non_registry=True)
    assert iban.is_non_registry is False


def test_iban_keeps_the_string_it_is_given():
    # Built at run time, so that nothing else holds a reference to it.
    text = "".join(["CY1700200128", "0000001200527600"])
    iban = IbanValidation(text)
    assert iban.stored_iban is text
    del text
    assert iban.stored_iban == "CY17002001280000001200527600"
    assert (iban.iban_bank_id, iban.iban_branch_id) == ("002", "00128")


def test_iban_from_str_subclass_gives_plain_str():
    class Text(str):
        pass

    iban = IbanValidation(Text(VALID_IBAN))
    assert type(iban.stored_iban) is str
    assert iban.stored_iban == VALID_IBAN
    assert (iban.iban_bank_id, iban.iban_branch_id) == ("212", "11009")


def test_iban_from_unusual_input():
    assert IbanValidation("AL4721211009000000023569874é").stored_iban is None
    for not_text in (None, 12, VALID_IBAN.encode()):
        try:
            IbanValidation(not_text)
        except TypeError:
            continue
        raise AssertionError(f"{not_text!r} was accepted")
    try:
        IbanValidation("AL\ud800")  # cannot be encoded in UTF-8
    except UnicodeEncodeError:
        return
    raise AssertionError("a lone surrogate was accepted")


def test_forbidden_checksum_error_code():
    for forbidden in ("00", "01", "99"):
        iban = "AL" + forbidden + VALID_IBAN[4:]
        assert (
            iban_validation_py.validate_iban_error_code(iban)
            == iban_validation_py.ERROR_INVALID_CHECKSUM
        )


def test_error_codes():
    m = iban_validation_py
    # `TooShort` is missing because it is never returned.
    cases = [
        (VALID_IBAN, m.ERROR_VALID, 0),
        ("", m.ERROR_MISSING_COUNTRY, 2),
        ("ZZ47212110090000000235698741", m.ERROR_INVALID_COUNTRY, 3),
        ("ALX7212110090000000235698741", m.ERROR_STRUCTURE_INCORRECT, 4),
        ("AL4721211009000000023569874", m.ERROR_INVALID_SIZE, 5),
        (INVALID_IBAN, m.ERROR_MODULO_INCORRECT, 6),
        ("AL00212110090000000235698741", m.ERROR_INVALID_CHECKSUM, 7),
    ]
    for iban, constant, value in cases:
        assert constant == value
        assert m.validate_iban_error_code(iban) == value, iban
        assert m.validate_iban_with_error(iban)[0] is (value == 0), iban

        spaced = " ".join(iban[i : i + 4] for i in range(0, len(iban), 4))
        # Documented difference: the print functions report "" as a wrong size.
        expected = value if iban else m.ERROR_INVALID_SIZE
        assert m.validate_print_iban_error_code(spaced) == expected, spaced
    assert m.validate_iban_with_error(VALID_IBAN) == (True, "")


def test_iban_source_file():
    version = iban_validation_py.REGISTRY_VERSION
    assert iban_validation_py.iban_source_file() == f"iban_registry_v{version}.txt"


def test_type_stub_covers_public_api():
    """The .pyi is maintained by hand: fail loudly when it drifts from the module."""
    import ast
    from pathlib import Path

    stub_path = Path(iban_validation_py.__file__).with_name("__init__.pyi")
    assert stub_path.is_file(), "py.typed package is missing its __init__.pyi"
    stub = ast.parse(stub_path.read_text())

    declared = set()
    for node in stub.body:
        if isinstance(node, (ast.FunctionDef, ast.ClassDef)):
            declared.add(node.name)
        elif isinstance(node, ast.AnnAssign) and isinstance(node.target, ast.Name):
            declared.add(node.target.id)

    exported = set(iban_validation_py.__all__)
    assert exported <= declared, f"missing from __init__.pyi: {sorted(exported - declared)}"
    assert declared <= exported, f"stubbed but not exported: {sorted(declared - exported)}"

    stubbed_class = next(n for n in stub.body if isinstance(n, ast.ClassDef))
    members = {n.name for n in stubbed_class.body if isinstance(n, ast.FunctionDef)}
    runtime = {n for n in dir(IbanValidation) if not n.startswith("_")}
    assert runtime <= members, f"missing from IbanValidation stub: {sorted(runtime - members)}"


test_validate_iban()
test_iban()
test_iban_keeps_the_string_it_is_given()
test_iban_from_str_subclass_gives_plain_str()
test_iban_from_unusual_input()
test_validate_print_iban()
test_validate_print_iban_with_error()
test_non_registry_default_rejected()
test_non_registry_opt_in_accepted()
test_non_registry_country_set_membership()
test_is_non_registry_getter_for_registry_country()
test_type_stub_covers_public_api()
test_forbidden_checksum_error_code()
test_error_codes()
test_iban_source_file()
