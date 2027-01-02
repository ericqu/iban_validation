//! The owned counterpart of [`Iban`].

use crate::{
    CountrySet, IBAN_MAX_LEN, Iban, PRINT_LIMIT, Separators, ValidationError, get_iban_fields_with,
    validate_iban_bytes_with,
};
use core::fmt;
use core::num::NonZeroU8;
use core::str::{self, FromStr};

/// Longest IBAN of any country.
const CAPACITY: usize = IBAN_MAX_LEN as usize;

/// Same, in print format: one space after each group of 4 characters, except the last one.
const PRINT_CAPACITY: usize = CAPACITY + (CAPACITY - 1) / 4;

/// A valid IBAN that owns its characters, in electronic format.
///
/// It can only be built from a valid IBAN, so a function that takes an `OwnedIban` need not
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
/// - `Debug` hides most of the IBAN, as it often ends up in logs. `Display` shows it in full: `{}` in
///   electronic format, `{:#}` in print format, in groups of four.
/// - To store an IBAN of a [non-registry](crate#non_registry-feature) country, use
///   [`OwnedIban::new_with`]: `parse` and `try_from` accept registry countries only.
///
/// ```
/// use iban_validation_rs::OwnedIban;
///
/// let iban: OwnedIban = "DE44500105175407324931".parse().unwrap();
/// assert_eq!(iban.as_str(), "DE44500105175407324931");
/// assert_eq!(iban.bank_id(), Some("50010517"));
/// assert_eq!(format!("{iban}"), "DE44500105175407324931");
/// assert_eq!(format!("{iban:#}"), "DE44 5001 0517 5407 3249 31");
///
/// // `parse` also accepts the print format, `new` does not.
/// assert_eq!("DE44 5001 0517 5407 3249 31".parse(), Ok(iban));
/// assert!(OwnedIban::new("DE44 5001 0517 5407 3249 31").is_err());
/// assert!("DE45500105175407324931".parse::<OwnedIban>().is_err());
/// ```
// The bytes after `len` are always 0, which the derived comparisons rely on. 0 sorts before any
// character, so the order is the one of the text.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct OwnedIban {
    bytes: [u8; CAPACITY],
    len: NonZeroU8,
}

impl OwnedIban {
    /// Validate an IBAN in electronic format and keep a copy. Registry countries only, see
    /// [`OwnedIban::new_with`].
    pub fn new(s: &str) -> Result<Self, ValidationError> {
        Self::new_with(s, CountrySet::Registry)
    }

    /// Same as [`OwnedIban::new`], but the accepted country set is chosen at runtime via `set`.
    pub fn new_with(s: &str, set: CountrySet) -> Result<Self, ValidationError> {
        validate_iban_bytes_with(s.as_bytes(), set)?;
        Self::copy_valid(s.as_bytes())
    }

    /// Validate an IBAN in print format and keep it in electronic format, without its spaces.
    ///
    /// Accepts the same input as [`validate_iban_str_print`](crate::validate_iban_str_print).
    /// Registry countries only, see [`OwnedIban::from_print_with`].
    pub fn from_print(s: &str) -> Result<Self, ValidationError> {
        Self::from_print_with(s, CountrySet::Registry)
    }

    /// Same as [`OwnedIban::from_print`], but the accepted country set is chosen at runtime via
    /// `set`.
    pub fn from_print_with(s: &str, set: CountrySet) -> Result<Self, ValidationError> {
        Self::from_print_with_separators(s, set, Separators::Spaces)
    }

    /// Same as [`OwnedIban::from_print_with`], but what may separate the characters is chosen with
    /// `separators`. None of them is kept.
    ///
    /// ```
    /// use iban_validation_rs::{CountrySet, OwnedIban, Separators};
    ///
    /// let iban = OwnedIban::from_print_with_separators(
    ///     "DE44-5001-0517-5407-3249-31",
    ///     CountrySet::Registry,
    ///     Separators::SpacesAndDashes,
    /// );
    /// assert_eq!(iban.unwrap().as_str(), "DE44500105175407324931");
    /// ```
    pub fn from_print_with_separators(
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

    /// The IBAN in electronic format, as ASCII bytes. Cheaper than [`OwnedIban::as_str`].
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

    /// The bank identifier, `None` when the country does not define one.
    pub fn bank_id(&self) -> Option<&str> {
        self.as_iban().bank_id()
    }

    /// The branch identifier, `None` when the country does not define one.
    pub fn branch_id(&self) -> Option<&str> {
        self.as_iban().branch_id()
    }

    /// The two-letter country code, e.g. `"DE"`.
    pub fn country_code(&self) -> &str {
        &self.as_str()[..2]
    }

    /// The check digits, from 2 to 98.
    pub fn check_digits(&self) -> u8 {
        (self.bytes[2] - b'0') * 10 + (self.bytes[3] - b'0')
    }

    /// The BBAN: what follows the country code and the check digits.
    pub fn bban(&self) -> &str {
        &self.as_str()[4..]
    }

    /// Borrow as an [`Iban`]. Does not validate again.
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
impl From<Iban<'_>> for OwnedIban {
    fn from(iban: Iban<'_>) -> Self {
        Self::copy_valid(iban.stored_iban.as_bytes()).expect("an Iban is always valid")
    }
}

/// Electronic or print format, and registry countries only. The electronic format is tried first,
/// so it is as fast as with [`OwnedIban::new`].
impl FromStr for OwnedIban {
    type Err = ValidationError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Self::new(s).or_else(|error| match s.contains(' ') {
            true => Self::from_print(s),
            false => Err(error),
        })
    }
}

/// Same as [`str::parse`].
impl TryFrom<&str> for OwnedIban {
    type Error = ValidationError;

    fn try_from(s: &str) -> Result<Self, Self::Error> {
        s.parse()
    }
}

impl AsRef<str> for OwnedIban {
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

/// The whole IBAN: `{}` in electronic format, to store or send it, and `{:#}` in print format, in
/// groups of four separated by spaces, to show it to a person.
impl fmt::Display for OwnedIban {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if !f.alternate() {
            return f.pad(self.as_str());
        }
        let mut print = [b' '; PRINT_CAPACITY];
        let mut end = 0;
        for (group, target) in self.as_bytes().chunks(4).zip(print.chunks_mut(5)) {
            target[..group.len()].copy_from_slice(group);
            end += group.len() + 1;
        }
        // No space after the last group.
        f.pad(str::from_utf8(&print[..end - 1]).expect("a valid IBAN is ASCII"))
    }
}

/// The country, the check digits and the last four characters: `OwnedIban(DE44...4931)`.
impl fmt::Debug for OwnedIban {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = self.as_str();
        write!(f, "OwnedIban({}...{})", &s[..4], &s[s.len() - 4..])
    }
}

#[cfg(feature = "serde")]
mod serde_impls {
    use super::OwnedIban;
    use core::fmt;
    use serde::{Deserialize, Deserializer, Serialize, Serializer, de};

    /// A string in electronic format. Needs the `serde` feature.
    impl Serialize for OwnedIban {
        fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
            serializer.serialize_str(self.as_str())
        }
    }

    /// Validates what it reads, like [`str::parse`]: electronic or print format, and registry
    /// countries only. An IBAN of another country can be serialized, but not read back, as accepting
    /// it is always an explicit choice: read a `String`, then call [`OwnedIban::new_with`]. Needs
    /// the `serde` feature.
    impl<'de> Deserialize<'de> for OwnedIban {
        fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
            struct Visitor;

            impl de::Visitor<'_> for Visitor {
                type Value = OwnedIban;

                fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                    f.write_str("an IBAN")
                }

                fn visit_str<E: de::Error>(self, s: &str) -> Result<OwnedIban, E> {
                    s.parse().map_err(E::custom)
                }
            }

            deserializer.deserialize_str(Visitor)
        }
    }
}
