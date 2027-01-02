use iban_validation_rs::{
    CountrySet, Iban, IbanBuf, Separators, ValidationError, validate_iban_str,
    validate_iban_str_print, validate_iban_str_print_sep,
};
use proptest::prelude::*;
use std::collections::{BTreeSet, HashSet};

const DE: &str = "DE44500105175407324931";
/// The longest (33) and the shortest (15) IBANs of the registry, and some in between.
const IBANS: &[&str] = &[
    DE,
    "RU0304452522540817810538091310419",
    "NO9386011117947",
    "MT84MALT011000012345MTLCAST001S",
    "AL47212110090000000235698741",
    "FR1420041010050500013M02606",
    "GB29NWBK60161331926819",
];

/// What the type promises at compile time: no lifetime, and cheap to move around.
#[test]
fn is_small_and_self_contained() {
    fn check<T: Copy + Send + Sync + Eq + Ord + std::hash::Hash + 'static>() {}
    check::<IbanBuf>();
    assert_eq!(size_of::<IbanBuf>(), 34);
    assert_eq!(size_of::<Option<IbanBuf>>(), 34);
}

#[test]
fn round_trips() {
    for s in IBANS {
        let iban = IbanBuf::new(s).unwrap();
        assert_eq!(iban.as_str(), *s);
        assert_eq!(iban.as_bytes(), s.as_bytes());
        assert_eq!(iban.as_ref() as &str, *s);
        assert_eq!(iban.to_string(), *s);
        assert_eq!(s.parse(), Ok(iban));
        assert_eq!(IbanBuf::try_from(*s), Ok(iban));
    }
}

#[test]
fn converts_to_and_from_the_borrowed_type() {
    for s in IBANS {
        let borrowed = Iban::new(s).unwrap();
        let owned = IbanBuf::from(borrowed.clone());
        assert_eq!(owned.as_iban(), borrowed);
        assert_eq!(owned.as_iban().bank_id(), borrowed.bank_id());
        assert_eq!(owned.as_iban().branch_id(), borrowed.branch_id());
        assert_eq!(owned.as_iban().country_code(), &s[..2]);
    }
}

#[test]
fn outlives_its_input() {
    let iban = {
        let input = String::from(DE);
        IbanBuf::new(&input).unwrap()
    };
    assert_eq!(iban.as_str(), DE);
}

#[test]
fn print_format_loses_its_spaces() {
    let expected = IbanBuf::new(DE).unwrap();
    for s in [
        "DE44 5001 0517 5407 3249 31",
        "  DE445001051754073249 31 ",
        DE,
    ] {
        assert_eq!(IbanBuf::from_print(s), Ok(expected), "{s:?}");
    }
    for s in [
        "DE44-5001-0517-5407-3249-31",
        "DE44\t500105175407324931",
        "",
        "    ",
    ] {
        assert!(IbanBuf::from_print(s).is_err(), "{s:?}");
    }
    // Strict functions do not accept spaces.
    assert!(IbanBuf::new("DE44 5001 0517 5407 3249 31").is_err());
}

#[test]
fn print_format_has_the_same_length_limit() {
    for spaces in [43, 44] {
        let s = format!("{DE}{}", " ".repeat(spaces));
        assert_eq!(IbanBuf::from_print(&s).is_ok(), s.len() <= 65);
        assert_eq!(validate_iban_str_print(&s).is_ok(), s.len() <= 65);
    }
}

#[test]
fn dashes_are_accepted_only_when_asked() {
    let expected = IbanBuf::new(DE).unwrap();
    let print = |s: &str, separators| {
        let owned = IbanBuf::from_print_sep(s, CountrySet::Registry, separators);
        let function = validate_iban_str_print_sep(s, CountrySet::Registry, separators);
        assert_eq!(owned.is_ok(), function.is_ok(), "{s:?}");
        owned
    };
    for s in [
        "DE44-5001-0517-5407-3249-31",
        "DE44 5001-0517 5407--3249 31",
        "-DE44500105175407324931 -",
    ] {
        assert_eq!(print(s, Separators::SpacesAndDashes), Ok(expected), "{s:?}");
        assert!(print(s, Separators::Spaces).is_err(), "{s:?}");
        assert!(print(s, Separators::default()).is_err(), "{s:?}");
    }
    for separators in [Separators::Spaces, Separators::SpacesAndDashes] {
        assert_eq!(
            print("DE44 5001 0517 5407 3249 31", separators),
            Ok(expected)
        );
        assert!(print("DE44-5001-0517-5407-3249-32", separators).is_err());
        // An underscore, an en dash, a non-breaking hyphen and a non-breaking space.
        for c in ['_', '\u{2013}', '\u{2011}', '\u{a0}'] {
            let s = format!("DE44{c}500105175407324931");
            assert!(print(&s, separators).is_err(), "{s:?}");
        }
    }
    for dashes in [43, 44] {
        let s = format!("{DE}{}", "-".repeat(dashes));
        assert_eq!(
            print(&s, Separators::SpacesAndDashes).is_ok(),
            s.len() <= 65
        );
    }
}

#[test]
fn errors_are_the_ones_of_the_strict_functions() {
    for s in [
        "",
        "D",
        "DE4",
        "XX00",
        "FR1234",
        "é",
        "DE45500105175407324931",
    ] {
        assert_eq!(
            IbanBuf::new(s).unwrap_err(),
            validate_iban_str(s).unwrap_err()
        );
    }
    assert_eq!(
        IbanBuf::new("FR1234"),
        Err(ValidationError::InvalidSizeForCountry)
    );
}

#[test]
fn case_is_kept_and_matters() {
    let upper = IbanBuf::new("MT84MALT011000012345MTLCAST001S").unwrap();
    let lower = IbanBuf::new("MT84MALT011000012345mtlcast001s").unwrap();
    assert_ne!(upper, lower);
    assert!(IbanBuf::new("mt84MALT011000012345MTLCAST001S").is_err());
}

#[test]
fn collections_use_the_text() {
    let ibans: Vec<IbanBuf> = IBANS.iter().map(|s| IbanBuf::new(s).unwrap()).collect();
    assert_eq!(ibans.iter().collect::<HashSet<_>>().len(), IBANS.len());
    let sorted: Vec<String> = ibans
        .iter()
        .collect::<BTreeSet<_>>()
        .into_iter()
        .map(ToString::to_string)
        .collect();
    let mut expected = IBANS.to_vec();
    expected.sort_unstable();
    assert_eq!(sorted, expected);
}

#[test]
fn debug_hides_the_account() {
    let iban = IbanBuf::new(DE).unwrap();
    assert_eq!(format!("{iban:?}"), "IbanBuf(DE44...4931)");
    assert_eq!(format!("{iban}"), DE);
    assert_eq!(format!("{iban:>24}"), format!("  {DE}"));
}

#[cfg(feature = "non_registry")]
#[test]
fn non_registry_countries_are_opt_in() {
    let ma = "MA64011519000001205000534921";
    assert_eq!(IbanBuf::new(ma), Err(ValidationError::InvalidCountry));
    assert!(ma.parse::<IbanBuf>().is_err());
    let iban = IbanBuf::new_with(ma, CountrySet::WithNonRegistry).unwrap();
    assert_eq!(iban.as_str(), ma);
    assert!(iban.as_iban().is_non_registry());
    assert_eq!(iban.as_iban().bank_id(), Some("011"));
    assert_eq!(iban.as_iban().branch_id(), Some("519"));
    let print = "MA64 0115 1900 0001 2050 0053 4921";
    assert!(IbanBuf::from_print(print).is_err());
    assert_eq!(
        IbanBuf::from_print_with(print, CountrySet::WithNonRegistry),
        Ok(iban)
    );
    let borrowed = Iban::new_with(ma, CountrySet::WithNonRegistry).unwrap();
    assert_eq!(iban.as_iban(), borrowed);
    assert_eq!(IbanBuf::from(borrowed.clone()), iban);
}

proptest! {
    /// Whatever the input, the type accepts what the functions accept.
    #[test]
    fn agrees_with_the_functions(s in "\\PC{0,80}") {
        prop_assert_eq!(IbanBuf::new(&s).is_ok(), validate_iban_str(&s).is_ok());
        prop_assert_eq!(IbanBuf::from_print(&s).is_ok(), validate_iban_str_print(&s).is_ok());
    }

    /// Same, for valid IBANs with one character replaced and some spaces.
    #[test]
    fn agrees_with_the_functions_near_valid_ibans(
        i in 0..IBANS.len(),
        at in any::<prop::sample::Index>(),
        c in "[0-9A-Za-z é-]",
        gaps in prop::collection::vec(" {0,2}|-", 33),
    ) {
        let mut chars: Vec<String> = IBANS[i].chars().map(String::from).collect();
        let at = at.index(chars.len());
        chars[at] = c;
        let s = chars.concat();
        prop_assert_eq!(IbanBuf::new(&s).is_ok(), validate_iban_str(&s).is_ok());

        let print: String = chars
            .iter()
            .zip(gaps)
            .map(|(c, gap)| format!("{c}{gap}"))
            .collect();
        for (print, separators, removed) in [
            (print.replace('-', " "), Separators::Spaces, &[' '][..]),
            (print.clone(), Separators::Spaces, &[' ']),
            (print, Separators::SpacesAndDashes, &[' ', '-']),
        ] {
            let set = CountrySet::Registry;
            let owned = IbanBuf::from_print_sep(&print, set, separators);
            let function = validate_iban_str_print_sep(&print, set, separators);
            prop_assert_eq!(owned.is_ok(), function.is_ok());
            let compact = print.replace(removed, "");
            if print.len() <= 65 {
                prop_assert_eq!(function.is_ok(), validate_iban_str(&compact).is_ok());
            }
            if let Ok(iban) = owned {
                prop_assert_eq!(iban.to_string(), compact);
            }
        }
    }
}
