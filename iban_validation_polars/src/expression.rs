use iban_validation_rs::{CountrySet, Iban};
use polars::prelude::*;
use pyo3_polars::derive::polars_expr;
use serde::Deserialize;

#[derive(Deserialize)]
struct ProcessKwargs {
    #[serde(default)]
    allow_non_registry: bool,
}

/// Output type of the expressions, which also rejects a column that is not a `String`.
///
/// Use this rather than `output_type=String`: pyo3-polars only catches panics when a
/// function is given, and reading a type this crate is not built for (e.g. Categorical)
/// panics, which would abort the Python process.
fn string_output(fields: &[Field]) -> PolarsResult<Field> {
    let field = &fields[0];
    polars_ensure!(
        field.dtype() == &DataType::String,
        SchemaMismatch: "expected a `String` column, got `{}`; cast it with `.cast(pl.String)`",
        field.dtype()
    );
    Ok(field.clone())
}

/// Appends `iban,bank_id,branch_id`, or nothing when the IBAN is invalid.
///
/// `out` is one buffer that polars clears and reuses for every row: only append to it, as
/// assigning a new `String` would allocate for each row.
fn process_iban_str_str(value: &str, set: CountrySet, out: &mut String) {
    if let Ok(iban) = Iban::new_with(value, set) {
        out.push_str(iban.get_iban());
        out.push(',');
        out.push_str(iban.iban_bank_id.unwrap_or_default());
        out.push(',');
        out.push_str(iban.iban_branch_id.unwrap_or_default());
    }
}

#[polars_expr(output_type_func=string_output)]
fn process_ibans(inputs: &[Series], kwargs: ProcessKwargs) -> PolarsResult<Series> {
    let set: CountrySet = kwargs.allow_non_registry.into();
    let ca = inputs[0].str()?;
    let out: StringChunked =
        ca.apply_into_string_amortized(|value, out| process_iban_str_str(value, set, out));
    Ok(out.into_series())
}

/// Classifies each IBAN as "registry", "non_registry", or "invalid", regardless of
/// caller-side `allow_non_registry` choice for `process_ibans` - this lets pipelines
/// filter/group on the country set in pure Polars.
fn country_status_str(value: &str, out: &mut String) {
    // Append to the reused buffer, see `process_iban_str_str`.
    out.push_str(match Iban::new_with(value, CountrySet::WithNonRegistry) {
        Ok(iban) if iban.is_non_registry() => "non_registry",
        Ok(_) => "registry",
        Err(_) => "invalid",
    });
}

#[polars_expr(output_type_func=string_output)]
fn country_status(inputs: &[Series]) -> PolarsResult<Series> {
    let ca = inputs[0].str()?;
    let out: StringChunked = ca.apply_into_string_amortized(country_status_str);
    Ok(out.into_series())
}
