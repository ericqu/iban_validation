use pyo3::prelude::*;
use pyo3::types::{PyFrozenSet, PyString};
use std::ops::Range;

/// Error codes for IBAN validation failures
enum IbanErrorCode {
    Valid = 0,
    /// Never returned, removed in 1.0.
    TooShort = 1,
    MissingCountry = 2,
    InvalidCountry = 3,
    StructureIncorrectForCountry = 4,
    InvalidSizeForCountry = 5,
    ModuloIncorrect = 6,
    InvalidChecksum = 7,
}

/// Maps a core validation error to the corresponding `IbanErrorCode`.
/// Single source of truth so adding a `ValidationError` variant only needs one update.
#[inline]
fn map_validation_error(err: iban_validation_rs::ValidationError) -> IbanErrorCode {
    match err {
        #[allow(deprecated)]
        iban_validation_rs::ValidationError::TooShort(_) => IbanErrorCode::TooShort,
        iban_validation_rs::ValidationError::MissingCountry => IbanErrorCode::MissingCountry,
        iban_validation_rs::ValidationError::InvalidCountry => IbanErrorCode::InvalidCountry,
        iban_validation_rs::ValidationError::StructureIncorrectForCountry => {
            IbanErrorCode::StructureIncorrectForCountry
        }
        iban_validation_rs::ValidationError::InvalidSizeForCountry => {
            IbanErrorCode::InvalidSizeForCountry
        }
        iban_validation_rs::ValidationError::ModuloIncorrect => IbanErrorCode::ModuloIncorrect,
        iban_validation_rs::ValidationError::InvalidChecksum => IbanErrorCode::InvalidChecksum,
    }
}

/// Indicate if the iban is valid or not
#[pyfunction]
#[pyo3(signature = (iban_t, *, allow_non_registry = false))]
fn validate_iban(iban_t: &str, allow_non_registry: bool) -> PyResult<bool> {
    match iban_validation_rs::validate_iban_str_with(iban_t, allow_non_registry.into()) {
        Ok(_) => Ok(true),
        Err(_) => Ok(false),
    }
}

/// Shared by the `validate_print_*` functions: spaces are ignored, and dashes when asked for.
fn validate_print(
    iban: &str,
    allow_non_registry: bool,
    allow_dashes: bool,
) -> Result<(), iban_validation_rs::ValidationError> {
    let separators = if allow_dashes {
        iban_validation_rs::Separators::SpacesAndDashes
    } else {
        iban_validation_rs::Separators::Spaces
    };
    iban_validation_rs::validate_iban_str_print_with_separators(
        iban,
        allow_non_registry.into(),
        separators,
    )
}

/// Indicate if the iban is valid or not, in 'print' format: spaces are ignored, and dashes with `allow_dashes`
#[pyfunction]
#[pyo3(signature = (iban_t, *, allow_non_registry = false, allow_dashes = false))]
fn validate_print_iban(
    iban_t: &str,
    allow_non_registry: bool,
    allow_dashes: bool,
) -> PyResult<bool> {
    match validate_print(iban_t, allow_non_registry, allow_dashes) {
        Ok(_) => Ok(true),
        Err(_) => Ok(false),
    }
}

/// Indicate if the iban is valid or not and provide an explanation when there is an error
/// Validate the IBAN and return a tuple of (bool, String)
#[pyfunction]
#[pyo3(signature = (iban_t, *, allow_non_registry = false))]
fn validate_iban_with_error(iban_t: &str, allow_non_registry: bool) -> PyResult<(bool, String)> {
    match iban_validation_rs::validate_iban_str_with(iban_t, allow_non_registry.into()) {
        Ok(_) => Ok((true, String::new())),
        Err(e) => Ok((false, format!("IBAN Validation failed: {e}"))),
    }
}

/// Validate the IBAN in 'print' (use-friendly / with extra spaces) and return an error code
/// Validate the IBAN and return a tuple of (bool, String)
#[pyfunction]
#[pyo3(signature = (iban_t, *, allow_non_registry = false, allow_dashes = false))]
fn validate_print_iban_with_error(
    iban_t: &str,
    allow_non_registry: bool,
    allow_dashes: bool,
) -> PyResult<(bool, String)> {
    match validate_print(iban_t, allow_non_registry, allow_dashes) {
        Ok(_) => Ok((true, String::new())),
        Err(e) => Ok((false, format!("IBAN Validation failed: {e}"))),
    }
}

/// Validate the IBAN and return an error code
/// Returns 0 if valid, or a specific error code (1-7) for different validation failures
#[pyfunction]
#[pyo3(signature = (iban_t, *, allow_non_registry = false))]
fn validate_iban_error_code(iban_t: &str, allow_non_registry: bool) -> PyResult<i32> {
    match iban_validation_rs::validate_iban_str_with(iban_t, allow_non_registry.into()) {
        Ok(_) => Ok(IbanErrorCode::Valid as i32),
        Err(e) => Ok(map_validation_error(e) as i32),
    }
}

/// Validate the IBAN in 'print' (use-friendly / with extra spaces) and return an error code
/// Returns 0 if valid, or a specific error code (1-7) for different validation failures
#[pyfunction]
#[pyo3(signature = (iban_t, *, allow_non_registry = false, allow_dashes = false))]
fn validate_print_iban_error_code(
    iban_t: &str,
    allow_non_registry: bool,
    allow_dashes: bool,
) -> PyResult<i32> {
    match validate_print(iban_t, allow_non_registry, allow_dashes) {
        Ok(_) => Ok(IbanErrorCode::Valid as i32),
        Err(e) => Ok(map_validation_error(e) as i32),
    }
}

/// Get original source file used
#[pyfunction]
fn iban_source_file() -> PyResult<&'static str> {
    Ok(iban_validation_rs::get_source_file())
}

/// What is kept of a valid IBAN.
struct ValidIban {
    /// The caller's own Python string: a new reference, not a copy.
    iban: Py<PyString>,
    /// Where the identifiers are in `iban`. They become Python strings only when read.
    bank_id: Option<Range<usize>>,
    branch_id: Option<Range<usize>>,
    /// whether the matched country is one of the non-registry countries
    is_non_registry: bool,
}

impl ValidIban {
    fn part<'py>(
        &self,
        py: Python<'py>,
        range: &Option<Range<usize>>,
    ) -> PyResult<Option<Bound<'py, PyString>>> {
        let Some(range) = range else { return Ok(None) };
        let iban = self.iban.bind(py).to_str()?;
        Ok(Some(PyString::new(py, &iban[range.clone()])))
    }
}

/// Provide a python class to encapsulate the results
#[pyclass(frozen)]
pub struct IbanValidation {
    /// `None` when the IBAN is not valid
    valid: Option<ValidIban>,
}

#[pymethods]
impl IbanValidation {
    /// Constructor for PyIban. Returns a dictionary-like object for Python.
    #[new]
    #[pyo3(signature = (s, *, allow_non_registry = false))]
    pub fn new(s: &Bound<'_, PyString>, allow_non_registry: bool) -> PyResult<Self> {
        let text = s.to_str()?;
        let Ok((fields, _)) =
            iban_validation_rs::validate_iban_with_data_with(text, allow_non_registry.into())
        else {
            return Ok(Self { valid: None });
        };
        // `stored_iban` is always a plain `str`, even for an instance of a subclass.
        let iban = if s.is_exact_instance_of::<PyString>() {
            s.clone()
        } else {
            PyString::new(s.py(), text)
        };
        Ok(Self {
            valid: Some(ValidIban {
                iban: iban.unbind(),
                bank_id: fields.bank_id_range(),
                branch_id: fields.branch_id_range(),
                is_non_registry: iban_validation_rs::is_non_registry_country(fields.ctry_cd),
            }),
        })
    }

    /// Expose the stored IBAN.
    #[getter]
    pub fn stored_iban(&self, py: Python<'_>) -> Option<Py<PyString>> {
        self.valid.as_ref().map(|valid| valid.iban.clone_ref(py))
    }

    /// Expose the bank ID if available.
    #[getter]
    pub fn iban_bank_id<'py>(&self, py: Python<'py>) -> PyResult<Option<Bound<'py, PyString>>> {
        match &self.valid {
            Some(valid) => valid.part(py, &valid.bank_id),
            None => Ok(None),
        }
    }

    /// Expose the branch ID if available.
    #[getter]
    pub fn iban_branch_id<'py>(&self, py: Python<'py>) -> PyResult<Option<Bound<'py, PyString>>> {
        match &self.valid {
            Some(valid) => valid.part(py, &valid.branch_id),
            None => Ok(None),
        }
    }

    /// Whether the matched country is a non-registry country (None when the IBAN is invalid).
    #[getter]
    pub fn is_non_registry(&self) -> Option<bool> {
        self.valid.as_ref().map(|valid| valid.is_non_registry)
    }
}

/// wrap the class and function into the module for python
#[pymodule]
fn iban_validation_py(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_function(wrap_pyfunction!(validate_iban, m)?)?;
    m.add_function(wrap_pyfunction!(validate_iban_with_error, m)?)?;
    m.add_function(wrap_pyfunction!(validate_iban_error_code, m)?)?;
    m.add_function(wrap_pyfunction!(validate_print_iban, m)?)?;
    m.add_function(wrap_pyfunction!(validate_print_iban_with_error, m)?)?;
    m.add_function(wrap_pyfunction!(validate_print_iban_error_code, m)?)?;
    m.add_function(wrap_pyfunction!(iban_source_file, m)?)?;
    m.add_class::<IbanValidation>()?;
    // Add error code constants to the module
    m.add("ERROR_VALID", 0)?;
    m.add("ERROR_TOO_SHORT", 1)?;
    m.add("ERROR_MISSING_COUNTRY", 2)?;
    m.add("ERROR_INVALID_COUNTRY", 3)?;
    m.add("ERROR_STRUCTURE_INCORRECT", 4)?;
    m.add("ERROR_INVALID_SIZE", 5)?;
    m.add("ERROR_MODULO_INCORRECT", 6)?;
    m.add("ERROR_INVALID_CHECKSUM", 7)?;

    // Two-letter codes of the opt-in, non-registry countries (see `allow_non_registry`).
    let non_registry_countries = iban_validation_rs::NON_REGISTRY_COUNTRIES
        .iter()
        .map(|cc| std::str::from_utf8(cc).unwrap());
    m.add(
        "NON_REGISTRY_COUNTRIES",
        PyFrozenSet::new(m.py(), non_registry_countries)?,
    )?;

    m.add("REGISTRY_VERSION", iban_validation_rs::REGISTRY_VERSION)?;
    m.add("__version__", env!("CARGO_PKG_VERSION"))?;
    Ok(())
}
