from __future__ import annotations

from pathlib import Path
from typing import TYPE_CHECKING

import polars as pl
from polars.plugins import register_plugin_function

if TYPE_CHECKING:
    # A private module of polars: only for type checkers, never needed at run time.
    from polars._typing import IntoExpr

PLUGIN_PATH = Path(__file__).parent


def _register(name: str, expr: IntoExpr, **options: bool) -> pl.Expr:
    return register_plugin_function(
        plugin_path=PLUGIN_PATH,
        function_name=name,
        args=expr,
        kwargs=options,
        is_elementwise=True,
    )


def process_ibans(
    expr: IntoExpr,
    *,
    allow_non_registry: bool = False,
    print_format: bool = False,
    allow_dashes: bool = False,
) -> pl.Expr:
    """validates IBANs and returns a String "iban,bank_id,branch_id" for each row

    An identifier the country does not define is left empty. An invalid IBAN gives an
    empty string, and a null stays null. To get three columns, `process_ibans_struct` is
    faster than splitting this string.

    expr: must be a pl.String column; cast Categorical or Enum columns first.

    allow_non_registry: when True, additionally accepts 22 countries whose
    account numbers have the shape of an IBAN but are not in the official SWIFT IBAN
    registry (community-sourced, weaker guarantees). Defaults to False (registry-only, same as before).

    print_format: when True, spaces are ignored, as in "DE44 5001 0517 5407 3249 31". The
    IBAN is returned without them.

    allow_dashes: when True, dashes are ignored as well as spaces, whatever `print_format` is."""
    return _register(
        "process_ibans",
        expr,
        allow_non_registry=allow_non_registry,
        print_format=print_format,
        allow_dashes=allow_dashes,
    )


def process_ibans_struct(
    expr: IntoExpr,
    *,
    allow_non_registry: bool = False,
    print_format: bool = False,
    allow_dashes: bool = False,
) -> pl.Expr:
    """validates IBANs and returns a struct with the String fields valid_iban, bank_id, branch_id

    An identifier the country does not define is null. An invalid or null IBAN gives
    three nulls. Use `.unnest()` on the dataframe to get three columns.

    expr: must be a pl.String column; cast Categorical or Enum columns first.

    allow_non_registry, print_format, allow_dashes: see `process_ibans`."""
    return _register(
        "process_ibans_struct",
        expr,
        allow_non_registry=allow_non_registry,
        print_format=print_format,
        allow_dashes=allow_dashes,
    )


def is_valid_iban(
    expr: IntoExpr,
    *,
    allow_non_registry: bool = False,
    print_format: bool = False,
    allow_dashes: bool = False,
) -> pl.Expr:
    """tells whether each IBAN is valid, as a Boolean (null stays null)

    The fastest expression when the identifiers are not needed.

    expr: must be a pl.String column; cast Categorical or Enum columns first.

    allow_non_registry, print_format, allow_dashes: see `process_ibans`."""
    return _register(
        "is_valid_iban",
        expr,
        allow_non_registry=allow_non_registry,
        print_format=print_format,
        allow_dashes=allow_dashes,
    )


def format_iban(
    expr: IntoExpr,
    *,
    allow_non_registry: bool = False,
    print_format: bool = False,
    allow_dashes: bool = False,
) -> pl.Expr:
    """returns each valid IBAN in groups of four, as in "DE44 5001 0517 5407 3249 31"

    To show IBANs to people. An invalid or null IBAN gives null.

    expr: must be a pl.String column; cast Categorical or Enum columns first.

    allow_non_registry, print_format, allow_dashes: what is accepted, see `process_ibans`."""
    return _register(
        "format_iban",
        expr,
        allow_non_registry=allow_non_registry,
        print_format=print_format,
        allow_dashes=allow_dashes,
    )


def country_status(
    expr: IntoExpr, *, print_format: bool = False, allow_dashes: bool = False
) -> pl.Expr:
    """classifies each IBAN as "registry", "non_registry", or "invalid" (null stays null)

    expr: must be a pl.String column; cast Categorical or Enum columns first.

    print_format, allow_dashes: see `process_ibans`."""
    return _register(
        "country_status", expr, print_format=print_format, allow_dashes=allow_dashes
    )

# def process_ibans_num(expr: IntoExpr) -> pl.Expr:
#     """validates IBAN and return struct with valid iban , bank identifier, and branch identifier when relevant"""
#     return register_plugin_function(
#         plugin_path=PLUGIN_PATH,
#         function_name="process_ibans_num",
#         args=expr,
#         is_elementwise=True,
#     )