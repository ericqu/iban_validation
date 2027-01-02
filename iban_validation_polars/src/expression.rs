use iban_validation_rs::{CountrySet, Iban, validate_iban_bytes_with};
use polars::prelude::*;
use polars_arrow::bitmap::BitmapBuilder;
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
        out.push_str(iban.bank_id().unwrap_or_default());
        out.push(',');
        out.push_str(iban.branch_id().unwrap_or_default());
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

/// The fields of the struct returned by `process_ibans_struct`.
const STRUCT_FIELDS: [&str; 3] = ["valid_iban", "bank_id", "branch_id"];

fn struct_output(fields: &[Field]) -> PolarsResult<Field> {
    let input = string_output(fields)?;
    let fields = STRUCT_FIELDS.map(|name| Field::new(name.into(), DataType::String));
    Ok(Field::new(
        input.name().clone(),
        DataType::Struct(fields.to_vec()),
    ))
}

/// Same as `process_ibans`, with the three values in the fields of a struct: nothing to
/// join here, nor to split afterwards.
#[polars_expr(output_type_func=struct_output)]
fn process_ibans_struct(inputs: &[Series], kwargs: ProcessKwargs) -> PolarsResult<Series> {
    let set: CountrySet = kwargs.allow_non_registry.into();
    let ca = inputs[0].str()?;

    let [iban, bank_id, branch_id] = STRUCT_FIELDS;
    let [mut bank_ids, mut branch_ids] =
        [bank_id, branch_id].map(|name| StringChunkedBuilder::new(name.into(), ca.len()));
    // The valid IBANs are the input itself with more nulls: the text is shared, not copied.
    let chunks = ca.downcast_iter().map(|array| {
        let mut is_valid = BitmapBuilder::with_capacity(array.len());
        for value in array.iter() {
            let iban = value.and_then(|value| Iban::new_with(value, set).ok());
            is_valid.push(iban.is_some());
            bank_ids.append_option(iban.as_ref().and_then(|iban| iban.bank_id()));
            branch_ids.append_option(iban.as_ref().and_then(|iban| iban.branch_id()));
        }
        array.clone().with_validity_typed(Some(is_valid.freeze()))
    });
    let ibans = StringChunked::from_chunk_iter(iban.into(), chunks);

    let columns = [ibans, bank_ids.finish(), branch_ids.finish()].map(IntoSeries::into_series);
    let out = StructChunked::from_series(ca.name().clone(), ca.len(), columns.iter())?;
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

fn boolean_output(fields: &[Field]) -> PolarsResult<Field> {
    let input = string_output(fields)?;
    Ok(Field::new(input.name().clone(), DataType::Boolean))
}

/// Whether each IBAN is valid; a null stays null.
#[polars_expr(output_type_func=boolean_output)]
fn is_valid_iban(inputs: &[Series], kwargs: ProcessKwargs) -> PolarsResult<Series> {
    let set: CountrySet = kwargs.allow_non_registry.into();
    let ca = inputs[0].str()?;
    let out: BooleanChunked = ca.apply_nonnull_values_generic(DataType::Boolean, |value| {
        validate_iban_bytes_with(value.as_bytes(), set).is_ok()
    });
    Ok(out.into_series())
}
