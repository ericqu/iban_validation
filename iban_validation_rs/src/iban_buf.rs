//! The owned counterpart of [`Iban`].

use crate::{
    CountrySet, IBAN_MAX_LEN, Iban, PRINT_LIMIT, Separators, ValidationError, get_iban_fields_with,
    validate_iban_bytes_with,
};
use std::fmt;
use std::num::NonZeroU8;
use std::str::{self, FromStr};

/// Longest IBAN of any country.
const CAPACITY: usize = IBAN_MAX_LEN as usize;

/// A valid IBAN that owns its characters, in electronic format.
///
/// It can only be built from a valid IBAN, so a function that takes an `IbanBuf` need not
/// validate it again. Unlike [`Iban`], it does not borrow the input: it can be stored, returned
/// or sent to another thread. It is stored inline: building, copying or dropping it never
/// allocates.
///
/// To only validate many IBANs, [`validate_iban_str`](crate::validate_iban_str) and [`Iban`] are
/// faster, as they copy nothing.
///
/// - The IBAN was valid for the [`REGISTRY_VERSION`](crate::REGISTRY_VERSION) of this build. This
///   does not say that the account exists.
/// - The text is kept as given, without the separators of the print format. Two IBANs that differ
///   only by the case of a letter are both valid where the country allows lowercase, and they are
///   not equal.
/// - `Debug` hides most of the IBAN, as it often ends up in logs. `Display` shows it in full.
/// - To store an IBAN of a [non-registry](crate#non_registry-feature) country, use
///   [`IbanBuf::new_with`]: `parse` and `try_from` accept registry countries only.
///
/// ```
/// use iban_validation_rs::IbanBuf;
///
/// let iban: IbanBuf = "DE44500105175407324931".parse().unwrap();
/// assert_eq!(iban.as_str(), "DE44500105175407324931");
/// assert_eq!(iban.as_iban().bank_id(), Some("50010517"));
///
/// assert_eq!(IbanBuf::from_print("DE44 5001 0517 5407 3249 31"), Ok(iban));
/// assert!("DE45500105175407324931".parse::<IbanBuf>().is_err());
/// ```
// The bytes after `len` are always 0, which the derived comparisons rely on. 0 sorts before any
// character, so the order is the one of the text.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct IbanBuf {
    bytes: [u8; CAPACITY],
    len: NonZeroU8,
}

impl IbanBuf {
    /// Validate an IBAN in electronic format and keep a copy. Registry countries only, see
    /// [`IbanBuf::new_with`].
    pub fn new(s: &str) -> Result<Self, ValidationError> {
        Self::new_with(s, CountrySet::Registry)
    }

    /// Same as [`IbanBuf::new`], but the accepted country set is chosen at runtime via `set`.
    pub fn new_with(s: &str, set: CountrySet) -> Result<Self, ValidationError> {
        validate_iban_bytes_with(s.as_bytes(), set)?;
        Self::copy_valid(s.as_bytes())
    }

    /// Validate an IBAN in print format and keep it in electronic format, without its spaces.
    ///
    /// Accepts the same input as [`validate_iban_str_print`](crate::validate_iban_str_print).
    /// Registry countries only, see [`IbanBuf::from_print_with`].
    pub fn from_print(s: &str) -> Result<Self, ValidationError> {
        Self::from_print_with(s, CountrySet::Registry)
    }

    /// Same as [`IbanBuf::from_print`], but the accepted country set is chosen at runtime via
    /// `set`.
    pub fn from_print_with(s: &str, set: CountrySet) -> Result<Self, ValidationError> {
        Self::from_print_sep(s, set, Separators::Spaces)
    }

    /// Same as [`IbanBuf::from_print_with`], but what may separate the characters is chosen with
    /// `separators`. None of them is kept.
    ///
    /// ```
    /// use iban_validation_rs::{CountrySet, IbanBuf, Separators};
    ///
    /// let iban = IbanBuf::from_print_sep(
    ///     "DE44-5001-0517-5407-3249-31",
    ///     CountrySet::Registry,
    ///     Separators::SpacesAndDashes,
    /// );
    /// assert_eq!(iban.unwrap().as_str(), "DE44500105175407324931");
    /// ```
    pub fn from_print_sep(
        s: &str,
        set: CountrySet,
        separators: Separators,
    ) -> Result<Self, ValidationError> {
        if s.len() > PRINT_LIMIT {
            return Err(ValidationError::InvalidSizeForCountry);
        }
        let mut bytes = [0; CAPACITY];
        let mut len = 0;
        for byte in s.bytes().filter(|b| !separators.contains(*b)) {
            *bytes
                .get_mut(len)
                .ok_or(ValidationError::InvalidSizeForCountry)? = byte;
            len += 1;
        }
        validate_iban_bytes_with(&bytes[..len], set)?;
        Self::copy_valid(&bytes[..len])
    }

    /// `valid` must be a valid IBAN. The error is never returned for one.
    fn copy_valid(valid: &[u8]) -> Result<Self, ValidationError> {
        let mut bytes = [0; CAPACITY];
        let target = bytes.get_mut(..valid.len());
        let len = u8::try_from(valid.len()).ok().and_then(NonZeroU8::new);
        let (Some(target), Some(len)) = (target, len) else {
            return Err(ValidationError::InvalidSizeForCountry);
        };
        target.copy_from_slice(valid);
        Ok(Self { bytes, len })
    }

    /// The IBAN in electronic format, as ASCII bytes. Cheaper than [`IbanBuf::as_str`].
    pub fn as_bytes(&self) -> &[u8] {
        &self.bytes[..usize::from(self.len.get())]
    }

    /// The IBAN in electronic format.
    ///
    /// This checks that the bytes are UTF-8 on each call, as this crate has no unsafe code: keep
    /// the result rather than calling it repeatedly in a hot loop.
    pub fn as_str(&self) -> &str {
        str::from_utf8(self.as_bytes()).expect("a valid IBAN is ASCII")
    }

    /// Borrow as an [`Iban`], which gives the bank and branch identifiers and the country. Does
    /// not validate again.
    #[allow(deprecated)] // the `iban_*_id` fields
    pub fn as_iban(&self) -> Iban<'_> {
        let s = self.as_str();
        // The widest set finds the definition whichever set the IBAN was validated with: a
        // country is never in both.
        let fields =
            get_iban_fields_with([self.bytes[0], self.bytes[1]], CountrySet::WithNonRegistry);
        Iban {
            stored_iban: s,
            iban_bank_id: fields
                .and_then(|f| f.bank_id_range())
                .and_then(|range| s.get(range)),
            iban_branch_id: fields
                .and_then(|f| f.branch_id_range())
                .and_then(|range| s.get(range)),
        }
    }
}

/// Does not validate again.
impl From<Iban<'_>> for IbanBuf {
    fn from(iban: Iban<'_>) -> Self {
        Self::copy_valid(iban.stored_iban.as_bytes()).expect("an Iban is always valid")
    }
}

/// Electronic format and registry countries only, like [`IbanBuf::new`].
impl FromStr for IbanBuf {
    type Err = ValidationError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Self::new(s)
    }
}

/// Electronic format and registry countries only, like [`IbanBuf::new`].
impl TryFrom<&str> for IbanBuf {
    type Error = ValidationError;

    fn try_from(s: &str) -> Result<Self, Self::Error> {
        Self::new(s)
    }
}

impl AsRef<str> for IbanBuf {
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

/// The whole IBAN, in electronic format.
impl fmt::Display for IbanBuf {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.pad(self.as_str())
    }
}

/// The country, the check digits and the last four characters: `IbanBuf(DE44...4931)`.
impl fmt::Debug for IbanBuf {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = self.as_str();
        write!(f, "IbanBuf({}...{})", &s[..4], &s[s.len() - 4..])
    }
}
