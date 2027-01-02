//! A short example illustrating a simple library usage
//!
//! ```
//! extern crate iban_validation_rs;
//! use iban_validation_rs::{validate_iban_str, Iban};
//!
//! // This function attempts to create an IBAN from the input string and displays the IBAN, bank ID, and branch ID if successful — or an error message if the creation fails.
//! fn display_iban_or_error(s: &str){
//!     match Iban::new(s) {
//!         Ok(iban) => {
//!             println!("IBAN: {}", iban.get_iban());
//!             match iban.bank_id() {
//!                 Some(bank_id) => println!("Bank ID: {}", bank_id),
//!                 None => println!("Bank ID: Not available"),
//!             }
//!             match iban.branch_id() {
//!                 Some(branch_id) => println!("Branch ID: {}", branch_id),
//!                 None => println!("Branch ID: Not available"),
//!             }
//!         }
//!         Err(e) => println!("Failed to create IBAN due to {:?} for input: {:?}", e, s),
//!     }
//! }
//!
//! fn main() {
//!     println!("okay? {:?}", validate_iban_str("DE44500105175407324931"));
//!     display_iban_or_error("DE44500105175407324931");
//!     display_iban_or_error("FR1234");
//! }
//! ```
//!
//! ## `non_registry` feature
//!
//! Off by default. When enabled, makes an additional 22 countries available
//! for validation: IBAN-shaped account numbers that are not published in the
//! official SWIFT IBAN registry (community-sourced from schwifty's
//! `overwrite.json`). Their structure specs carry weaker guarantees than the
//! default, registry-backed country set.
//!
//! Compiling in the feature does not change the default behavior: functions
//! such as [`validate_iban_str`] and [`Iban::new`] remain registry-only. To
//! opt into the non-registry country set at runtime, use the `_with` variants
//! ([`validate_iban_str_with`], [`validate_iban_str_print_with`],
//! [`Iban::new_with`], [`OwnedIban::new_with`]) with [`CountrySet::WithNonRegistry`].
//!
//! The crate is `no_std`, and never allocates.
//!
//! ## Keeping an IBAN
//!
//! [`Iban`] borrows its input. To store a validated IBAN, return it from a function or use
//! `.parse()`, there is [`OwnedIban`], which owns its text without any heap allocation.
//!
//! ## Errors
//!
//! Whether an IBAN is valid is stable. For an invalid IBAN, the [`ValidationError`] is one of
//! its actual problems. If there are several, which one is reported is unspecified and may
//! change between functions or versions. [`ValidationError::ModuloIncorrect`] is reported only
//! when the country, length and characters are all correct.
//!
//! For example `XX00` has an unknown country and forbidden check digits:
//! [`validate_iban_str`] reports the first and [`validate_iban_str_print`] the second.

#![cfg_attr(not(test), no_std)]

use core::error::Error;
use core::fmt;
use core::ops::Range;
use iban_definition::{IBAN_DEFINITIONS, NON_REGISTRY_IBAN_DEFINITIONS};
use windows::Windows;

// The generated table fills the deprecated `*_pos_*` fields.
#[allow(deprecated)]
mod iban_definition;
#[cfg(feature = "non_registry")]
pub use iban_definition::NON_REGISTRY_COUNTRIES;
mod owned_iban;
mod windows;
pub use iban_definition::{IBAN_MAX_LEN, IBAN_MIN_LEN, REGISTRY_VERSION};
pub use owned_iban::OwnedIban;

/// Selects which country set validation should accept.
///
/// `Registry` (the default) only accepts the official SWIFT IBAN registry
/// countries. `WithNonRegistry` additionally accepts the opt-in, community-sourced
/// countries gated behind the `non_registry` Cargo feature; when that feature is
/// not compiled in, `WithNonRegistry` behaves identically to `Registry`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CountrySet {
    #[default]
    Registry,
    WithNonRegistry,
}

impl From<bool> for CountrySet {
    /// `true` maps to [`CountrySet::WithNonRegistry`], `false` to the default
    /// [`CountrySet::Registry`]. Lets callers write `allow_non_registry.into()`.
    fn from(allow_non_registry: bool) -> Self {
        if allow_non_registry {
            CountrySet::WithNonRegistry
        } else {
            CountrySet::Registry
        }
    }
}

/// What may separate the characters of an IBAN in print format.
///
/// The standard (ISO 13616) uses spaces, which is the default. Some people write dashes instead:
/// `DE44-5001-0517-5407-3249-31`. Accepting them is always an explicit choice, with
/// [`validate_iban_str_print_with_separators`], [`validate_iban_bytes_print_with_separators`] or
/// [`OwnedIban::from_print_with_separators`].
///
/// Only the ASCII space and the ASCII dash (`-`) count, not the longer dashes or the non-breaking
/// spaces that a word processor may insert. Separators are ignored anywhere, in any number.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum Separators {
    /// Spaces only.
    #[default]
    Spaces,
    /// Spaces and dashes, even both in the same IBAN.
    SpacesAndDashes,
}

impl Separators {
    #[inline(always)]
    fn contains(self, byte: u8) -> bool {
        match self {
            Separators::Spaces => byte == b' ',
            Separators::SpacesAndDashes => byte == b' ' || byte == b'-',
        }
    }
}

/// Longest input in print format, separators included.
const PRINT_LIMIT: usize = 65;

/// The characters accepted at one position, as named by the registry.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum CharClass {
    /// `n`: digits
    N,
    /// `a`: uppercase letters
    A,
    /// `c`: digits and letters of either case
    C,
}

/// indicate which information is expected from the Iban Registry and in the record.
#[derive(Default, Debug, Clone, PartialEq)]
pub struct IbanFields {
    /// two-letter country codes as per ISO 3166-1
    pub ctry_cd: [u8; 2],
    /// position of bank identifier starting point
    #[deprecated(note = "private in 1.0, use `bank_id_range()`")]
    pub bank_id_pos_s: Option<usize>,
    /// position of bank identifier end point
    #[deprecated(note = "private in 1.0, use `bank_id_range()`")]
    pub bank_id_pos_e: Option<usize>,
    /// position of branch identifier starting point
    #[deprecated(note = "private in 1.0, use `branch_id_range()`")]
    pub branch_id_pos_s: Option<usize>,
    /// position of branch identifier end point
    #[deprecated(note = "private in 1.0, use `branch_id_range()`")]
    pub branch_id_pos_e: Option<usize>,
    /// accepted characters for each position of the BBAN (generated from the python code)
    bban_structure: &'static [CharClass],
}

#[allow(deprecated)] // the `*_pos_*` fields
impl IbanFields {
    /// Where the bank identifier is in a full IBAN of this country: 0-based, end
    /// excluded, so `&iban[range]` is the identifier. `None` when the country defines none.
    ///
    /// The `bank_id_pos_*` fields are the registry's own positions instead: 1-based, end
    /// included, and counted from the start of the BBAN (after the country code and the
    /// check digits).
    #[inline]
    pub fn bank_id_range(&self) -> Option<Range<usize>> {
        iban_range(self.bank_id_pos_s, self.bank_id_pos_e)
    }

    /// Same as [`IbanFields::bank_id_range`], for the branch identifier.
    #[inline]
    pub fn branch_id_range(&self) -> Option<Range<usize>> {
        iban_range(self.branch_id_pos_s, self.branch_id_pos_e)
    }
}

/// internal utility
/// Convert registry positions (1-based, inclusive, within the BBAN) to a range in the IBAN.
#[inline]
fn iban_range(start: Option<usize>, end: Option<usize>) -> Option<Range<usize>> {
    // The BBAN starts after 4 characters: country code and check digits.
    Some(start? + 3..end? + 4)
}

/// indicate what types of error the iban validation can detect
///
/// When an IBAN has several problems, which one is reported is unspecified, see
/// [Errors](crate#errors).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum ValidationError {
    /// the test Iban is too short for the country
    ///
    /// Note: never returned (a short input is reported as `MissingCountry` or
    /// `InvalidSizeForCountry`).
    #[deprecated(note = "never returned, removed in 1.0")]
    TooShort(usize),
    /// There is no country in the IBAN
    MissingCountry,
    /// There is no valid country in the IBAN
    InvalidCountry,
    /// Does not follow the structure for the country
    StructureIncorrectForCountry,
    /// The size of the IBAN is not what it should be for the country
    InvalidSizeForCountry,
    /// the modulo mod97 computation for the IBAN is invalid.
    ModuloIncorrect,
    /// The check digits are 00, 01 or 99. They pass the mod 97 test whenever 97, 98 or 02 do:
    /// accepting them would give two valid IBANs to the same account. ISO 13616-1:2020 (note in
    /// 6.3) says that "the check digits can only be in the range \[02..98\]".
    InvalidChecksum,
}
impl fmt::Display for ValidationError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            #[allow(deprecated)]
            ValidationError::TooShort(len) => write!(
                f,
                "The input Iban is too short to be an IBAN {len} (minimum length is 4)"
            ),
            ValidationError::MissingCountry => write!(
                f,
                "The input Iban does not appear to start with 2 letters representing a two-letter country code"
            ),
            ValidationError::InvalidCountry => write!(
                f,
                "the input Iban the first two-letter do not match a valid country"
            ),
            ValidationError::StructureIncorrectForCountry => write!(
                f,
                "The characters founds in the input Iban do not follow the country's Iban structure"
            ),
            ValidationError::InvalidSizeForCountry => write!(
                f,
                "The length of the input Iban does not match the length for that country"
            ),
            ValidationError::ModuloIncorrect => write!(
                f,
                "The calculated mod97 for the iban indicates an incorrect Iban"
            ),
            ValidationError::InvalidChecksum => {
                write!(f, "The checksum is invalid it can not be 00, 01 or 99")
            }
        }
    }
}
impl Error for ValidationError {}

/// Marks a character that its class does not accept in [`CHAR_VALUES`].
const REJECTED: u8 = u8::MAX;

/// `CHAR_VALUES[class][byte]` is the mod 97 value of `byte` (0-9 for a digit, 10-35 for a
/// letter), or [`REJECTED`]. One lookup both checks and converts a character.
static CHAR_VALUES: [[u8; 256]; 3] = generate_char_values();

const fn generate_char_values() -> [[u8; 256]; 3] {
    let mut table = [[REJECTED; 256]; 3];
    let mut i = 0;
    while i < 256 {
        let byte = i as u8;
        if byte.is_ascii_digit() {
            table[CharClass::N as usize][i] = byte - b'0';
            table[CharClass::C as usize][i] = byte - b'0';
        } else if byte.is_ascii_uppercase() {
            table[CharClass::A as usize][i] = byte - b'A' + 10;
            table[CharClass::C as usize][i] = byte - b'A' + 10;
        } else if byte.is_ascii_lowercase() {
            table[CharClass::C as usize][i] = byte - b'a' + 10;
        }
        i += 1;
    }
    table
}

/// Add one character to the mod 97 of the characters before it, checking its class.
#[inline(always)]
fn mod97_step(acc: u8, class: CharClass, byte: u8) -> Result<u8, ValidationError> {
    match CHAR_VALUES[class as usize][byte as usize] {
        REJECTED => Err(ValidationError::StructureIncorrectForCountry),
        value => Ok(MFF_ARRAY[acc as usize][value as usize]),
    }
}

/// Add the first 4 characters, which the IBAN checksum takes last.
///
/// The country must have been looked up before: its two characters are then known to be
/// uppercase letters, so they need neither a check nor a lookup.
#[inline(always)]
fn mod97_head(acc: u8, head: [u8; 4]) -> Result<u8, ValidationError> {
    debug_assert!(head[0].is_ascii_uppercase() && head[1].is_ascii_uppercase());
    let digit = |byte: u8| match CHAR_VALUES[CharClass::N as usize][byte as usize] {
        REJECTED => Err(ValidationError::StructureIncorrectForCountry),
        value => Ok(value as u32),
    };
    let check = digit(head[2])? * 10 + digit(head[3])?;
    // 'A' is 10, 'B' is 11...
    let letter = |byte: u8| (byte - b'A' + 10) as u32;
    let country = letter(head[0]) * 100 + letter(head[1]);
    // The head is 6 digits long once converted, and 10^6 mod 97 = 27.
    Ok(((acc as u32 * 27 + country * 100 + check) % 97) as u8)
}

/// Position of a country code in a [`CountryIndex`], `None` when not two uppercase letters.
#[inline]
const fn index_position(cc: [u8; 2]) -> Option<usize> {
    if cc[0].is_ascii_uppercase() && cc[1].is_ascii_uppercase() {
        Some((cc[0] - b'A') as usize * 26 + (cc[1] - b'A') as usize)
    } else {
        None
    }
}

/// For every possible country code, where its definition is in a table, or [`NO_COUNTRY`].
type CountryIndex = [u8; 26 * 26];
const NO_COUNTRY: u8 = u8::MAX;
static REGISTRY_INDEX: CountryIndex = generate_index(&IBAN_DEFINITIONS);
static NON_REGISTRY_INDEX: CountryIndex = generate_index(&NON_REGISTRY_IBAN_DEFINITIONS);
static REGISTRY_WINDOWS: [Windows; IBAN_DEFINITIONS.len()] = windows::generate(&IBAN_DEFINITIONS);
static NON_REGISTRY_WINDOWS: [Windows; NON_REGISTRY_IBAN_DEFINITIONS.len()] =
    windows::generate(&NON_REGISTRY_IBAN_DEFINITIONS);

/// Evaluated at compile time, so the assertions are compile errors.
const fn generate_index(definitions: &[IbanFields]) -> CountryIndex {
    assert!(definitions.len() < NO_COUNTRY as usize);
    let mut index = [NO_COUNTRY; 26 * 26];
    let mut i = 0;
    while i < definitions.len() {
        let Some(position) = index_position(definitions[i].ctry_cd) else {
            panic!("a country code is not two uppercase letters");
        };
        assert!(index[position] == NO_COUNTRY, "duplicate country code");
        index[position] = i as u8;
        i += 1;
    }
    index
}

#[inline]
fn find(
    cc: [u8; 2],
    index: &CountryIndex,
    definitions: &'static [IbanFields],
    windows: &'static [Windows],
) -> Option<(&'static IbanFields, &'static Windows)> {
    // `get` covers NO_COUNTRY: no table is that long, see `generate_index`.
    let position = index[index_position(cc)?] as usize;
    Some((definitions.get(position)?, windows.get(position)?))
}

/// Look up a country's definition in the given [`CountrySet`]: the registry first, then
/// the opt-in countries (none when the `non_registry` feature is not compiled in).
#[inline]
fn get_iban_fields_with(cc: [u8; 2], set: CountrySet) -> Option<&'static IbanFields> {
    get_country(cc, set).map(|(fields, _)| fields)
}

/// Same as [`get_iban_fields_with`], with what [`windows::check`] needs.
#[inline]
fn get_country(cc: [u8; 2], set: CountrySet) -> Option<(&'static IbanFields, &'static Windows)> {
    find(cc, &REGISTRY_INDEX, &IBAN_DEFINITIONS, &REGISTRY_WINDOWS).or_else(|| match set {
        CountrySet::Registry => None,
        CountrySet::WithNonRegistry => find(
            cc,
            &NON_REGISTRY_INDEX,
            &NON_REGISTRY_IBAN_DEFINITIONS,
            &NON_REGISTRY_WINDOWS,
        ),
    })
}

/// Whether `cc` identifies one of the opt-in, non-registry countries (always
/// `false` when the `non_registry` feature is not compiled in).
pub fn is_non_registry_country(cc: [u8; 2]) -> bool {
    find(
        cc,
        &NON_REGISTRY_INDEX,
        &NON_REGISTRY_IBAN_DEFINITIONS,
        &NON_REGISTRY_WINDOWS,
    )
    .is_some()
}

/// const storage for the comprehensive modulo operation
static MFF_ARRAY: [[u8; 36]; 97] = generate_mff_array();

/// internal utility
/// build an array of precomputed modulo operations
/// the maximum should be 9635 (96 the largest previous, 35 a Z the largest possible)
const fn generate_mff_array() -> [[u8; 36]; 97] {
    let mut array: [[u8; 36]; 97] = [[0; 36]; 97];
    let mut pseudo_acc = 0u8;

    while pseudo_acc < 97 {
        let mut pseudo_newchar = 0u8;

        while pseudo_newchar < 36 {
            let mut result: u32 = pseudo_acc as u32;
            result *= if pseudo_newchar < 10 { 10 } else { 100 }; // Multiply by 10 (or 100 for two-digit numbers)
            // result =  if result == 0 {10} else {result * if pseudo_newchar < 10 {10} else {100}} ; // Multiply by 10 (or 100 for two-digit numbers)
            result = (result + pseudo_newchar as u32) % 97; // and add new digit
            array[pseudo_acc as usize][pseudo_newchar as usize] = result as u8;

            pseudo_newchar += 1;
        }

        pseudo_acc += 1;
    }
    array
}

/// Indicates which file was used a source
pub const fn get_source_file() -> &'static str {
    include_str!("../data/iban_sourcefile.txt")
}

/// Indicates the version used. to be used in other modules like the c wrapper where this infomration is not available.
pub const fn get_version() -> &'static str {
    env!("CARGO_PKG_VERSION")
}

/// Validate an IBAN in electronic format, and give the definition of its country.
///
/// The definition gives the position of the identifiers, see [`IbanFields::bank_id_range`]
/// and [`IbanFields::branch_id_range`]. The `bool` is always `true`: an invalid IBAN is an
/// `Err`.
pub fn validate_iban_with_data(input_iban: &str) -> Result<(&IbanFields, bool), ValidationError> {
    validate_iban_with_data_with(input_iban, CountrySet::Registry)
}

/// Same as [`validate_iban_with_data`], but the accepted country set is chosen at
/// runtime via `set`.
pub fn validate_iban_with_data_with(
    input_iban: &str,
    set: CountrySet,
) -> Result<(&IbanFields, bool), ValidationError> {
    validate_iban_bytes_with(input_iban.as_bytes(), set).map(|iban_data| (iban_data, true))
}

/// Validate an IBAN in electronic format given as bytes, and give the definition of its
/// country. The accepted country set is chosen with `set`.
///
/// The input need not be UTF-8: any non-ASCII byte makes the IBAN invalid. This suits data
/// that comes from C or from a file, as there is no need to check the encoding first.
///
/// ```
/// use iban_validation_rs::{CountrySet, ValidationError, validate_iban_bytes_with};
///
/// let iban = b"AL47212110090000000235698741";
/// let fields = validate_iban_bytes_with(iban, CountrySet::Registry).unwrap();
/// assert_eq!(&iban[fields.bank_id_range().unwrap()], b"212");
///
/// assert_eq!(
///     validate_iban_bytes_with(b"\xff\xff47", CountrySet::Registry),
///     Err(ValidationError::InvalidCountry)
/// );
/// ```
pub fn validate_iban_bytes_with(
    bytes: &[u8],
    set: CountrySet,
) -> Result<&'static IbanFields, ValidationError> {
    let Some(&country) = bytes.first_chunk::<2>() else {
        return Err(ValidationError::MissingCountry);
    };
    let (iban_data, windows) = get_country(country, set).ok_or(ValidationError::InvalidCountry)?;

    let Some((&head, bban)) = bytes.split_first_chunk::<4>() else {
        return Err(ValidationError::InvalidSizeForCountry);
    };
    if bban.len() != iban_data.bban_structure.len() {
        return Err(ValidationError::InvalidSizeForCountry);
    }

    // forbidden checksums: it cannot be 00, 01 or 99
    if matches!(&head[2..], b"00" | b"01" | b"99") {
        return Err(ValidationError::InvalidChecksum);
    }

    match windows::check(bytes, windows) {
        Some(true) => return Ok(iban_data),
        Some(false) => return Err(ValidationError::ModuloIncorrect),
        None => {}
    }

    // Decides what the windows cannot, and finds the error.
    let mut acc = 0;
    for (&class, &byte) in iban_data.bban_structure.iter().zip(bban) {
        acc = mod97_step(acc, class, byte)?;
    }
    acc = mod97_head(acc, head)?;

    if acc == 1 {
        Ok(iban_data)
    } else {
        Err(ValidationError::ModuloIncorrect)
    }
}

/// Validate than an Iban is valid according to the registry information
/// return true when Iban is fine, otherwise returns Error.
pub fn validate_iban_str(input_iban: &str) -> Result<bool, ValidationError> {
    validate_iban_str_with(input_iban, CountrySet::Registry)
}

/// Same as [`validate_iban_str`], but the accepted country set is chosen at
/// runtime via `set`.
pub fn validate_iban_str_with(input_iban: &str, set: CountrySet) -> Result<bool, ValidationError> {
    validate_iban_with_data_with(input_iban, set).map(|(_, is_valid)| is_valid)
}

/// Validate an IBAN in user-friendly (print) format.
/// Spaces are allowed and ignored.
/// Other characters are rejected; to accept dashes too, see [`validate_iban_str_print_with_separators`].
///
/// Accepts exactly the IBANs that [`validate_iban_str`] accepts once the spaces are
/// removed, for an input of at most 65 bytes, spaces included. For an *invalid* input the
/// two can report a different [`ValidationError`]: the length is only known at the end of
/// the single pass here, so another problem may be found first. For example a German IBAN
/// with a missing digit and a `?` is `InvalidSizeForCountry` in strict mode and
/// `StructureIncorrectForCountry` here.
pub fn validate_iban_str_print(input: &str) -> Result<bool, ValidationError> {
    validate_iban_str_print_with(input, CountrySet::Registry)
}

/// Same as [`validate_iban_str_print`], but the accepted country set is chosen at
/// runtime via `set`.
pub fn validate_iban_str_print_with(input: &str, set: CountrySet) -> Result<bool, ValidationError> {
    validate_iban_bytes_print_with(input.as_bytes(), set).map(|_| true)
}

/// Same as [`validate_iban_str_print_with`], but what may separate the characters is chosen
/// with `separators`. Gives nothing for a valid IBAN, as the other functions will from 1.0: their
/// `bool` is always `true`.
///
/// ```
/// use iban_validation_rs::{CountrySet, Separators, validate_iban_str_print_with_separators};
///
/// let check = |s, separators| {
///     validate_iban_str_print_with_separators(s, CountrySet::Registry, separators)
/// };
/// assert!(check("DE44-5001-0517-5407-3249-31", Separators::SpacesAndDashes).is_ok());
/// assert!(check("DE44 5001 0517 5407 3249 31", Separators::SpacesAndDashes).is_ok());
/// assert!(check("DE44-5001-0517-5407-3249-31", Separators::Spaces).is_err());
/// ```
pub fn validate_iban_str_print_with_separators(
    input: &str,
    set: CountrySet,
    separators: Separators,
) -> Result<(), ValidationError> {
    validate_iban_bytes_print_with_separators(input.as_bytes(), set, separators).map(|_| ())
}

/// Same as [`validate_iban_str_print_with`], for bytes that need not be UTF-8, see
/// [`validate_iban_bytes_with`]. Gives the definition of the country: its ranges apply to the
/// IBAN without its spaces.
pub fn validate_iban_bytes_print_with(
    input: &[u8],
    set: CountrySet,
) -> Result<&'static IbanFields, ValidationError> {
    validate_print(input, set, |byte| Separators::Spaces.contains(byte))
}

/// Same as [`validate_iban_bytes_print_with`], but what may separate the characters is chosen
/// with `separators`. The ranges of the definition apply to the IBAN without its separators.
pub fn validate_iban_bytes_print_with_separators(
    input: &[u8],
    set: CountrySet,
    separators: Separators,
) -> Result<&'static IbanFields, ValidationError> {
    match separators {
        Separators::Spaces => validate_iban_bytes_print_with(input, set),
        Separators::SpacesAndDashes => validate_print(input, set, |byte| {
            Separators::SpacesAndDashes.contains(byte)
        }),
    }
}

/// Compiled once for each kind of separators, so that accepting more of them costs nothing to
/// those who do not.
#[inline(always)]
fn validate_print(
    input: &[u8],
    set: CountrySet,
    is_separator: impl Fn(u8) -> bool,
) -> Result<&'static IbanFields, ValidationError> {
    let mut raw = input.iter().copied();

    let mut logical = raw
        .by_ref()
        .take(PRINT_LIMIT)
        .filter(|byte| !is_separator(*byte));

    // Read country + check digits
    let mut head = [0u8; 4];
    for position in &mut head {
        *position = logical
            .next()
            .ok_or(ValidationError::InvalidSizeForCountry)?;
    }

    let identified_country: [u8; 2] = [head[0], head[1]];

    // Forbidden checksums
    match &head[2..4] {
        [b'0', b'0'] | [b'0', b'1'] | [b'9', b'9'] => return Err(ValidationError::InvalidChecksum),
        _ => {}
    }

    let iban_data =
        get_iban_fields_with(identified_country, set).ok_or(ValidationError::InvalidCountry)?;

    let mut acc = 0;
    for &class in iban_data.bban_structure {
        let byte = logical
            .next()
            .ok_or(ValidationError::InvalidSizeForCountry)?;
        acc = mod97_step(acc, class, byte)?;
    }

    // Anything left, even a separator past the limit: input too long
    if logical.next().is_some() || raw.next().is_some() {
        return Err(ValidationError::InvalidSizeForCountry);
    }

    acc = mod97_head(acc, head)?;

    if acc == 1 {
        Ok(iban_data)
    } else {
        Err(ValidationError::ModuloIncorrect)
    }
}

/// Validate than an Iban is valid according to the registry information
/// Give the results by numerical values (0,0 when the optional part is missing).
/// This is meant to be used in c wrapper when copying value is expensive.
pub fn validate_iban_get_numeric(
    input_iban: &str,
) -> Result<(bool, u8, u8, u8, u8), ValidationError> {
    validate_iban_get_numeric_with(input_iban, CountrySet::Registry)
}

/// Same as [`validate_iban_get_numeric`], but the accepted country set is chosen
/// at runtime via `set`.
pub fn validate_iban_get_numeric_with(
    input_iban: &str,
    set: CountrySet,
) -> Result<(bool, u8, u8, u8, u8), ValidationError> {
    let (iban_data, result) = validate_iban_with_data_with(input_iban, set)?;

    let bank = iban_data.bank_id_range().unwrap_or(0..0);
    let branch = iban_data.branch_id_range().unwrap_or(0..0);

    Ok((
        result,
        bank.start as u8,
        bank.end as u8,
        branch.start as u8,
        branch.end as u8,
    ))
}

/// A valid IBAN, with its bank and branch identifiers when the country defines them.
///
/// Everything is borrowed from the validated input, nothing is copied. An owned `String`
/// would cost a heap allocation per IBAN, which is not ideal for bulk processing. The input
/// must therefore outlive the `Iban`; to keep a value for longer, convert it to an [`OwnedIban`],
/// which does not allocate either.
// Not `Copy`: adding it to an existing type is a breaking change, for 1.0 only.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Iban<'a> {
    /// Private, so that it is read-only: see [`Iban::get_iban`].
    stored_iban: &'a str,
    /// Bank identifier when relevant
    #[deprecated(note = "private in 1.0, use `bank_id()`")]
    pub iban_bank_id: Option<&'a str>,
    /// Branch identifier when relevant
    #[deprecated(note = "private in 1.0, use `branch_id()`")]
    pub iban_branch_id: Option<&'a str>,
}

/// building a valid Iban (validate and take the relavant slices).
#[allow(deprecated)] // the `iban_*_id` fields
impl<'a> Iban<'a> {
    /// Validate an IBAN in electronic format (no spaces, country code in uppercase) and find
    /// its bank and branch identifiers. Registry countries only, see [`Iban::new_with`].
    ///
    /// ```
    /// use iban_validation_rs::{Iban, ValidationError};
    ///
    /// let iban = Iban::new("DE44500105175407324931").unwrap();
    /// assert_eq!(iban.bank_id(), Some("50010517"));
    /// assert_eq!(iban.branch_id(), None); // Germany does not define one
    ///
    /// assert_eq!(Iban::new("FR1234").unwrap_err(), ValidationError::InvalidSizeForCountry);
    /// ```
    pub fn new(s: &'a str) -> Result<Self, ValidationError> {
        Self::new_with(s, CountrySet::Registry)
    }

    /// Same as [`Iban::new`], but the accepted country set is chosen at runtime
    /// via `set`.
    pub fn new_with(s: &'a str, set: CountrySet) -> Result<Self, ValidationError> {
        let (iban_data, _) = validate_iban_with_data_with(s, set)?;

        Ok(Self {
            stored_iban: s,
            iban_bank_id: iban_data.bank_id_range().and_then(|range| s.get(range)),
            iban_branch_id: iban_data.branch_id_range().and_then(|range| s.get(range)),
        })
    }

    /// get read-only access to the Iban
    pub fn get_iban(&self) -> &'a str {
        self.stored_iban
    }

    /// The bank identifier, `None` when the country does not define one.
    ///
    /// ```
    /// let iban = iban_validation_rs::Iban::new("DE44500105175407324931").unwrap();
    /// assert_eq!(iban.bank_id(), Some("50010517"));
    /// assert_eq!(iban.branch_id(), None);
    /// ```
    pub fn bank_id(&self) -> Option<&'a str> {
        self.iban_bank_id
    }

    /// The branch identifier, `None` when the country does not define one.
    pub fn branch_id(&self) -> Option<&'a str> {
        self.iban_branch_id
    }

    /// The two-letter country code, e.g. `"DE"`.
    pub fn country_code(&self) -> &'a str {
        &self.stored_iban[..2]
    }

    /// Whether the country is one of the opt-in, non-registry ones. Only possible with
    /// [`Iban::new_with`] and [`CountrySet::WithNonRegistry`].
    pub fn is_non_registry(&self) -> bool {
        let cc = self.stored_iban.as_bytes();
        is_non_registry_country([cc[0], cc[1]])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // Tests exercising only the public API live in `tests/validation_tests.rs` and
    // `tests/property_tests.rs` as integration tests. This module keeps tests that need
    // access to private internals (char classifiers, the mod97 table, the generated
    // registry data).

    /// Every byte in every class, against the plain definition of the classes.
    #[test]
    fn char_values_match_the_class_definitions() {
        for byte in 0..=u8::MAX {
            let value = (byte as char).to_digit(36).map(|v| v as u8);
            for (class, accepted) in [
                (CharClass::N, byte.is_ascii_digit()),
                (CharClass::A, byte.is_ascii_uppercase()),
                (CharClass::C, byte.is_ascii_alphanumeric()),
            ] {
                let expected = if accepted { value.unwrap() } else { REJECTED };
                assert_eq!(CHAR_VALUES[class as usize][byte as usize], expected);
            }
        }
    }

    /// Independently recomputes the mod-97 folding step (ISO 7064 MOD 97-10) for every
    /// (accumulator, digit) pair and compares it against the compile-time-generated
    /// MFF_ARRAY, guarding against transcription errors in `generate_mff_array`.
    #[test]
    fn mff_array_matches_naive_mod97_fold() {
        for acc in 0u32..97 {
            for digit in 0u32..36 {
                let multiplier = if digit < 10 { 10 } else { 100 };
                let expected = (acc * multiplier + digit) % 97;
                assert_eq!(
                    MFF_ARRAY[acc as usize][digit as usize] as u32, expected,
                    "mismatch at acc={acc}, digit={digit}"
                );
            }
        }
    }

    /// Sanity-checks a table of per-country registry data: every definition's
    /// bank/branch positions must be internally consistent and within bounds, guarding
    /// against a bad regeneration from `iban_validation_preprocess/pre_process_registry.py`.
    #[allow(deprecated)] // the `*_pos_*` fields
    fn assert_definitions_consistent(defs: &[IbanFields]) {
        for fields in defs {
            let len = fields.bban_structure.len();
            assert!(len > 0, "{:?} has no structure", fields.ctry_cd);

            if let (Some(s), Some(e)) = (fields.bank_id_pos_s, fields.bank_id_pos_e) {
                assert!(s <= e, "{:?} bank_id start after end", fields.ctry_cd);
                assert!(e <= len, "{:?} bank_id end out of bounds", fields.ctry_cd);
            }

            if let (Some(s), Some(e)) = (fields.branch_id_pos_s, fields.branch_id_pos_e) {
                assert!(s <= e, "{:?} branch_id start after end", fields.ctry_cd);
                assert!(e <= len, "{:?} branch_id end out of bounds", fields.ctry_cd);
            }

            if let (Some(bank_e), Some(branch_s)) = (fields.bank_id_pos_e, fields.branch_id_pos_s) {
                assert!(
                    branch_s > bank_e,
                    "{:?} branch_id overlaps bank_id",
                    fields.ctry_cd
                );
            }
        }
    }

    #[test]
    fn registry_definitions_are_internally_consistent() {
        assert_definitions_consistent(&iban_definition::IBAN_DEFINITIONS);
    }

    /// Same sanity checks as `registry_definitions_are_internally_consistent`, applied
    /// to the opt-in, non-registry country definitions.
    #[test]
    #[cfg(feature = "non_registry")]
    fn non_registry_definitions_are_internally_consistent() {
        assert_definitions_consistent(&iban_definition::NON_REGISTRY_IBAN_DEFINITIONS);
    }

    /// Every possible two-byte code finds exactly the definition carrying that code.
    #[test]
    fn country_index_finds_every_definition_and_nothing_else() {
        for code in 0..=u16::MAX {
            let cc = code.to_be_bytes();
            for (set, tables) in [
                (CountrySet::Registry, vec![&IBAN_DEFINITIONS[..]]),
                (
                    CountrySet::WithNonRegistry,
                    vec![&IBAN_DEFINITIONS[..], &NON_REGISTRY_IBAN_DEFINITIONS[..]],
                ),
            ] {
                let expected = tables.into_iter().flatten().find(|f| f.ctry_cd == cc);
                assert_eq!(get_iban_fields_with(cc, set), expected, "{cc:?}");
            }
        }
    }

    /// What validation did before `windows`: one table lookup per character, for every IBAN.
    fn validate_with_table_walk(
        bytes: &[u8],
        set: CountrySet,
    ) -> Result<&'static IbanFields, ValidationError> {
        let Some(&country) = bytes.first_chunk::<2>() else {
            return Err(ValidationError::MissingCountry);
        };
        let fields = get_iban_fields_with(country, set).ok_or(ValidationError::InvalidCountry)?;
        if bytes.len() != fields.bban_structure.len() + 4 {
            return Err(ValidationError::InvalidSizeForCountry);
        }
        if matches!(&bytes[2..4], b"00" | b"01" | b"99") {
            return Err(ValidationError::InvalidChecksum);
        }
        match table_walk(bytes, fields.bban_structure)? {
            1 => Ok(fields),
            _ => Err(ValidationError::ModuloIncorrect),
        }
    }

    /// The remainder modulo 97, computed one character at a time.
    fn table_walk(iban: &[u8], structure: &[CharClass]) -> Result<u8, ValidationError> {
        use CharClass::{A, N};
        let (head, bban) = iban.split_at(4);
        let classes = structure.iter().chain(&[A, A, N, N]);
        classes
            .zip(bban.iter().chain(head))
            .try_fold(0, |acc, (&class, &byte)| mod97_step(acc, class, byte))
    }

    /// Deterministic random numbers, as the crate has no dependency for them.
    struct Random(u64);

    impl Random {
        fn below(&mut self, limit: usize) -> usize {
            self.0 ^= self.0 << 13;
            self.0 ^= self.0 >> 7;
            self.0 ^= self.0 << 17;
            (self.0 >> 20) as usize % limit
        }

        fn pick(&mut self, characters: &[u8]) -> u8 {
            characters[self.below(characters.len())]
        }

        /// A valid IBAN. `c` has the characters to use where the class is `C`.
        fn iban(&mut self, country: [u8; 2], structure: &[CharClass], c: &[u8]) -> Vec<u8> {
            let mut iban = vec![country[0], country[1], b'0', b'0'];
            iban.extend(structure.iter().map(|class| match class {
                CharClass::N => self.pick(DIGITS),
                CharClass::A => self.pick(UPPERCASE),
                CharClass::C => self.pick(c),
            }));
            let check = 98 - table_walk(&iban, structure).unwrap();
            iban[2..4].copy_from_slice(&[b'0' + check / 10, b'0' + check % 10]);
            iban
        }
    }

    const DIGITS: &[u8] = b"0123456789";
    const UPPERCASE: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZ";
    const ALPHANUMERIC: &[u8] = b"0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz";

    /// The same result as the table walk, and the same error, on valid and damaged IBANs of
    /// every country.
    #[test]
    fn same_result_as_the_table_walk() {
        let mut random = Random(0x9E37_79B9_7F4A_7C15);
        let registry = IBAN_DEFINITIONS.iter();
        for fields in registry.chain(&NON_REGISTRY_IBAN_DEFINITIONS) {
            for round in 0..200 {
                let c = if round % 2 == 0 { DIGITS } else { ALPHANUMERIC };
                let valid = random.iban(fields.ctry_cd, fields.bban_structure, c);
                assert_eq!(
                    validate_iban_bytes_with(&valid, CountrySet::WithNonRegistry),
                    Ok(fields)
                );

                let position = random.below(valid.len());
                let other = random.below(valid.len());
                let mut damaged = vec![valid.clone(); 7];
                damaged[1][position] = random.pick(ALPHANUMERIC);
                damaged[2][position] = random.below(256) as u8;
                damaged[3].swap(position, other);
                damaged[4].remove(position);
                damaged[5].insert(position, random.pick(DIGITS));
                damaged[6][2..4].copy_from_slice([b"00", b"01", b"99"][random.below(3)]);
                for iban in &damaged {
                    for set in [CountrySet::Registry, CountrySet::WithNonRegistry] {
                        assert_eq!(
                            validate_iban_bytes_with(iban, set),
                            validate_with_table_walk(iban, set),
                            "{:?}",
                            String::from_utf8_lossy(iban)
                        );
                    }
                }
            }
        }
    }

    /// Every length the two windows can cover, including those that no country uses, with each
    /// class at every position.
    #[test]
    fn windows_agree_with_the_table_walk_for_every_length() {
        use CharClass::{A, C, N};
        static CLASSES: [CharClass; 31] = [
            N, A, C, N, A, C, N, A, C, N, A, C, N, A, C, N, A, C, N, A, C, N, A, C, N, A, C, N, A,
            C, N,
        ];
        let mut random = Random(0x2545_F491_4F6C_DD1D);
        for len in 15..=33 {
            for first_class in 0..3 {
                let structure = &CLASSES[first_class..first_class + len - 4];
                let fields = IbanFields {
                    ctry_cd: *b"QZ",
                    bban_structure: structure,
                    ..Default::default()
                };
                let [windows] = windows::generate(&[fields]);
                for _ in 0..200 {
                    let mut iban = random.iban(*b"QZ", structure, DIGITS);
                    // Shorter than a window: left to the table walk.
                    let expected = (len >= 16).then_some(true);
                    assert_eq!(windows::check(&iban, &windows), expected, "length {len}");

                    // Any change after the country code, which the lookup checked already.
                    let position = 2 + random.below(len - 2);
                    iban[position] = random.below(256) as u8;
                    if let Some(is_valid) = windows::check(&iban, &windows) {
                        assert_eq!(
                            table_walk(&iban, structure).map(|acc| acc == 1),
                            Ok(is_valid)
                        );
                    }
                }
            }
        }
    }
}
