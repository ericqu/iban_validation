use iban_validation_rs::{
    CountrySet, Iban, OwnedIban, Separators, validate_iban_bytes_print_with_separators,
    validate_iban_bytes_with,
};
use polars::prelude::*;
use polars_arrow::bitmap::BitmapBuilder;
use pyo3_polars::derive::polars_expr;
use serde::Deserialize;
use std::fmt::Write;

/// The parameters of every expression.
#[derive(Clone, Copy, Deserialize)]
struct ProcessKwargs {
    #[serde(default)]
    allow_non_registry: bool,
    #[serde(default)]
    print_format: bool,
    #[serde(default)]
    allow_dashes: bool,
}

impl ProcessKwargs {
    fn countries(self) -> CountrySet {
        self.allow_non_registry.into()
    }

    /// What to ignore in the text, `None` for the electronic format only.
    fn separators(self) -> Option<Separators> {
        match (self.print_format, self.allow_dashes) {
            (_, true) => Some(Separators::SpacesAndDashes),
            (true, false) => Some(Separators::Spaces),
            (false, false) => None,
        }
    }

    /// Validates the text and gives the IBAN to `read`, `None` when it is invalid. An `Iban`
    /// borrows its text, which must be copied first when there are separators to remove.
    fn with_iban<R>(self, text: &str, read: impl FnOnce(Option<Iban>) -> R) -> R {
        match self.separators() {
            None => read(Iban::new_with(text, self.countries()).ok()),
            Some(separators) => {
                let iban =
                    OwnedIban::from_print_with_separators(text, self.countries(), separators).ok();
                read(iban.as_ref().map(OwnedIban::as_iban))
            }
        }
    }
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
fn process_iban_str_str(value: &str, kwargs: ProcessKwargs, out: &mut String) {
    kwargs.with_iban(value, |iban| {
        if let Some(iban) = iban {
            out.push_str(iban.get_iban());
            out.push(',');
            out.push_str(iban.bank_id().unwrap_or_default());
            out.push(',');
            out.push_str(iban.branch_id().unwrap_or_default());
        }
    });
}

#[polars_expr(output_type_func=string_output)]
fn process_ibans(inputs: &[Series], kwargs: ProcessKwargs) -> PolarsResult<Series> {
    let ca = inputs[0].str()?;
    let out: StringChunked =
        ca.apply_into_string_amortized(|value, out| process_iban_str_str(value, kwargs, out));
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
    let ca = inputs[0].str()?;

    let [iban, bank_id, branch_id] = STRUCT_FIELDS;
    let [mut bank_ids, mut branch_ids] =
        [bank_id, branch_id].map(|name| StringChunkedBuilder::new(name.into(), ca.len()));
    let mut append_ids = |iban: Option<&Iban>| {
        bank_ids.append_option(iban.and_then(|iban| iban.bank_id()));
        branch_ids.append_option(iban.and_then(|iban| iban.branch_id()));
    };
    let ibans = if kwargs.separators().is_none() {
        // The valid IBANs are the input itself with more nulls: the text is shared, not copied.
        let set = kwargs.countries();
        let chunks = ca.downcast_iter().map(|array| {
            let mut is_valid = BitmapBuilder::with_capacity(array.len());
            for value in array.iter() {
                let iban = value.and_then(|value| Iban::new_with(value, set).ok());
                is_valid.push(iban.is_some());
                append_ids(iban.as_ref());
            }
            array.clone().with_validity_typed(Some(is_valid.freeze()))
        });
        StringChunked::from_chunk_iter(iban.into(), chunks)
    } else {
        // Without the separators, the text differs from the input.
        let mut ibans = StringChunkedBuilder::new(iban.into(), ca.len());
        for value in ca.iter() {
            kwargs.with_iban(value.unwrap_or_default(), |iban| {
                ibans.append_option(iban.as_ref().map(|iban| iban.get_iban()));
                append_ids(iban.as_ref());
            });
        }
        ibans.finish()
    };

    let columns = [ibans, bank_ids.finish(), branch_ids.finish()].map(IntoSeries::into_series);
    let out = StructChunked::from_series(ca.name().clone(), ca.len(), columns.iter())?;
    Ok(out.into_series())
}

/// Classifies each IBAN as "registry", "non_registry", or "invalid", regardless of
/// caller-side `allow_non_registry` choice for `process_ibans` - this lets pipelines
/// filter/group on the country set in pure Polars.
fn country_status_str(value: &str, kwargs: ProcessKwargs, out: &mut String) {
    // Append to the reused buffer, see `process_iban_str_str`.
    out.push_str(kwargs.with_iban(value, |iban| match iban {
        Some(iban) if iban.is_non_registry() => "non_registry",
        Some(_) => "registry",
        None => "invalid",
    }));
}

#[polars_expr(output_type_func=string_output)]
fn country_status(inputs: &[Series], kwargs: ProcessKwargs) -> PolarsResult<Series> {
    let kwargs = ProcessKwargs {
        allow_non_registry: true,
        ..kwargs
    };
    let ca = inputs[0].str()?;
    let out: StringChunked =
        ca.apply_into_string_amortized(|value, out| country_status_str(value, kwargs, out));
    Ok(out.into_series())
}

/// Each valid IBAN in groups of four separated by spaces, null when it is invalid.
#[polars_expr(output_type_func=string_output)]
fn format_iban(inputs: &[Series], kwargs: ProcessKwargs) -> PolarsResult<Series> {
    let ca = inputs[0].str()?;
    let mut out = StringChunkedBuilder::new(ca.name().clone(), ca.len());
    // Reused for every row, to allocate once.
    let mut print = String::new();
    for value in ca.iter() {
        kwargs.with_iban(value.unwrap_or_default(), |iban| match iban {
            Some(iban) => {
                print.clear();
                write!(print, "{:#}", OwnedIban::from(iban))
                    .expect("writing to a String cannot fail");
                out.append_value(&print);
            }
            None => out.append_null(),
        });
    }
    Ok(out.finish().into_series())
}

fn boolean_output(fields: &[Field]) -> PolarsResult<Field> {
    let input = string_output(fields)?;
    Ok(Field::new(input.name().clone(), DataType::Boolean))
}

/// Whether each IBAN is valid; a null stays null.
#[polars_expr(output_type_func=boolean_output)]
fn is_valid_iban(inputs: &[Series], kwargs: ProcessKwargs) -> PolarsResult<Series> {
    let set = kwargs.countries();
    let ca = inputs[0].str()?;
    let out: BooleanChunked = match kwargs.separators() {
        None => ca.apply_nonnull_values_generic(DataType::Boolean, |value| {
            validate_iban_bytes_with(value.as_bytes(), set).is_ok()
        }),
        Some(separators) => ca.apply_nonnull_values_generic(DataType::Boolean, |value| {
            validate_iban_bytes_print_with_separators(value.as_bytes(), set, separators).is_ok()
        }),
    };
    Ok(out.into_series())
}
