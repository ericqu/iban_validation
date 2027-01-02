use iban_validation_rs::{
    CountrySet, Iban, OwnedIban, Separators, ValidationError, validate_iban_str,
    validate_iban_str_print, validate_iban_str_print_with_separators,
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
    check::<OwnedIban>();
    assert_eq!(size_of::<OwnedIban>(), 34);
    assert_eq!(size_of::<Option<OwnedIban>>(), 34);
}

#[test]
fn round_trips() {
    for s in IBANS {
        let iban = OwnedIban::new(s).unwrap();
        assert_eq!(iban.as_str(), *s);
        assert_eq!(iban.as_bytes(), s.as_bytes());
        assert_eq!(iban.as_ref() as &str, *s);
        assert_eq!(iban.to_string(), *s);
        assert_eq!(s.parse(), Ok(iban));
        assert_eq!(OwnedIban::try_from(*s), Ok(iban));
    }
}

#[test]
fn converts_to_and_from_the_borrowed_type() {
    for s in IBANS {
        let borrowed = Iban::new(s).unwrap();
        let owned = OwnedIban::from(borrowed.clone());
        assert_eq!(owned.as_iban(), borrowed);
        assert_eq!(owned.as_iban().bank_id(), borrowed.bank_id());
        assert_eq!(owned.as_iban().branch_id(), borrowed.branch_id());
        assert_eq!(owned.as_iban().country_code(), &s[..2]);
        assert_eq!(owned.bank_id(), borrowed.bank_id());
        assert_eq!(owned.branch_id(), borrowed.branch_id());
        assert_eq!(owned.country_code(), &s[..2]);
        assert_eq!(owned.check_digits(), s[2..4].parse::<u8>().unwrap());
        assert_eq!(owned.bban(), &s[4..]);
    }
}

#[test]
fn outlives_its_input() {
    let iban = {
        let input = String::from(DE);
        OwnedIban::new(&input).unwrap()
    };
    assert_eq!(iban.as_str(), DE);
}

#[test]
fn print_format_loses_its_spaces() {
    let expected = OwnedIban::new(DE).unwrap();
    for s in [
        "DE44 5001 0517 5407 3249 31",
        "  DE445001051754073249 31 ",
        DE,
    ] {
        assert_eq!(OwnedIban::from_print(s), Ok(expected), "{s:?}");
    }
    for s in [
        "DE44-5001-0517-5407-3249-31",
        "DE44\t500105175407324931",
        "",
        "    ",
    ] {
        assert!(OwnedIban::from_print(s).is_err(), "{s:?}");
    }
    // Strict functions do not accept spaces.
    assert!(OwnedIban::new("DE44 5001 0517 5407 3249 31").is_err());
}

#[test]
fn parse_accepts_both_formats() {
    let expected = OwnedIban::new(DE).unwrap();
    for s in [
        DE,
        "DE44 5001 0517 5407 3249 31",
        " DE445001051754073249 31 ",
    ] {
        assert_eq!(s.parse(), Ok(expected), "{s:?}");
        assert_eq!(OwnedIban::try_from(s), Ok(expected), "{s:?}");
    }
    for s in [
        "DE44-5001-0517-5407-3249-31",
        "DE44\t500105175407324931",
        " ",
    ] {
        assert!(s.parse::<OwnedIban>().is_err(), "{s:?}");
    }
    // The error is about the IBAN, not about its spaces.
    assert_eq!(
        "DE44 5001 0517 5407 3249 32".parse::<OwnedIban>(),
        Err(ValidationError::ModuloIncorrect)
    );
}

#[test]
fn display_writes_both_formats() {
    for (s, print) in [
        (DE, "DE44 5001 0517 5407 3249 31"),
        ("NO9386011117947", "NO93 8601 1117 947"),
        // A whole last group: no space after it.
        ("AT611904300234573201", "AT61 1904 3002 3457 3201"),
        // The longest.
        (
            "RU0304452522540817810538091310419",
            "RU03 0445 2522 5408 1781 0538 0913 1041 9",
        ),
    ] {
        let iban = OwnedIban::new(s).unwrap();
        assert_eq!(format!("{iban}"), s);
        assert_eq!(format!("{iban:#}"), print);
        assert_eq!(print.parse(), Ok(iban));
    }
    let iban = OwnedIban::new("NO9386011117947").unwrap();
    assert_eq!(format!("{iban:>#20}"), "  NO93 8601 1117 947");
}

#[test]
fn print_format_has_the_same_length_limit() {
    for spaces in [43, 44] {
        let s = format!("{DE}{}", " ".repeat(spaces));
        assert_eq!(OwnedIban::from_print(&s).is_ok(), s.len() <= 65);
        assert_eq!(validate_iban_str_print(&s).is_ok(), s.len() <= 65);
    }
}

#[test]
fn dashes_are_accepted_only_when_asked() {
    let expected = OwnedIban::new(DE).unwrap();
    let print = |s: &str, separators| {
        let owned = OwnedIban::from_print_with_separators(s, CountrySet::Registry, separators);
        let function = validate_iban_str_print_with_separators(s, CountrySet::Registry, separators);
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
            OwnedIban::new(s).unwrap_err(),
            validate_iban_str(s).unwrap_err()
        );
    }
    assert_eq!(
        OwnedIban::new("FR1234"),
        Err(ValidationError::InvalidSizeForCountry)
    );
}

#[test]
fn case_is_kept_and_matters() {
    let upper = OwnedIban::new("MT84MALT011000012345MTLCAST001S").unwrap();
    let lower = OwnedIban::new("MT84MALT011000012345mtlcast001s").unwrap();
    assert_ne!(upper, lower);
    assert!(OwnedIban::new("mt84MALT011000012345MTLCAST001S").is_err());
}

#[test]
fn collections_use_the_text() {
    let ibans: Vec<OwnedIban> = IBANS.iter().map(|s| OwnedIban::new(s).unwrap()).collect();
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
    let iban = OwnedIban::new(DE).unwrap();
    assert_eq!(format!("{iban:?}"), "OwnedIban(DE44...4931)");
    assert_eq!(format!("{iban}"), DE);
    assert_eq!(format!("{iban:>24}"), format!("  {DE}"));
}

#[cfg(feature = "non_registry")]
#[test]
fn non_registry_countries_are_opt_in() {
    let ma = "MA64011519000001205000534921";
    assert_eq!(OwnedIban::new(ma), Err(ValidationError::InvalidCountry));
    assert!(ma.parse::<OwnedIban>().is_err());
    let iban = OwnedIban::new_with(ma, CountrySet::WithNonRegistry).unwrap();
    assert_eq!(iban.as_str(), ma);
    assert!(iban.as_iban().is_non_registry());
    assert_eq!(iban.as_iban().bank_id(), Some("011"));
    assert_eq!(iban.as_iban().branch_id(), Some("519"));
    let print = "MA64 0115 1900 0001 2050 0053 4921";
    assert!(OwnedIban::from_print(print).is_err());
    assert_eq!(
        OwnedIban::from_print_with(print, CountrySet::WithNonRegistry),
        Ok(iban)
    );
    let borrowed = Iban::new_with(ma, CountrySet::WithNonRegistry).unwrap();
    assert_eq!(iban.as_iban(), borrowed);
    assert_eq!(OwnedIban::from(borrowed.clone()), iban);
}

#[cfg(feature = "serde")]
#[test]
fn serde_validates_what_it_reads() {
    let json = format!("\"{DE}\"");
    let iban: OwnedIban = serde_json::from_str(&json).unwrap();
    assert_eq!(iban, OwnedIban::new(DE).unwrap());
    assert_eq!(serde_json::to_string(&iban).unwrap(), json);
    for valid in [
        // What the crate iban_validate writes.
        "\"DE44 5001 0517 5407 3249 31\"",
        // An escape makes serde_json give a temporary string instead of a borrowed one.
        "\"\\u0044E44500105175407324931\"",
    ] {
        assert_eq!(serde_json::from_str::<OwnedIban>(valid).unwrap(), iban);
    }
    let absent: Option<OwnedIban> = serde_json::from_str("null").unwrap();
    assert_eq!(absent, None);
    for invalid in ["\"DE45500105175407324931\"", "\"\"", "12", "null"] {
        let error = serde_json::from_str::<OwnedIban>(invalid).unwrap_err();
        // The IBAN must not end up in logs.
        assert!(!error.to_string().contains("50010517"), "{error}");
    }
}

proptest! {
    /// Whatever the input, the type accepts what the functions accept.
    #[test]
    fn agrees_with_the_functions(s in "\\PC{0,80}") {
        prop_assert_eq!(OwnedIban::new(&s).is_ok(), validate_iban_str(&s).is_ok());
        prop_assert_eq!(OwnedIban::from_print(&s).is_ok(), validate_iban_str_print(&s).is_ok());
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
        prop_assert_eq!(OwnedIban::new(&s).is_ok(), validate_iban_str(&s).is_ok());
        prop_assert_eq!(s.parse::<OwnedIban>().is_ok(), validate_iban_str_print(&s).is_ok());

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
            let owned = OwnedIban::from_print_with_separators(&print, set, separators);
            let function = validate_iban_str_print_with_separators(&print, set, separators);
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
