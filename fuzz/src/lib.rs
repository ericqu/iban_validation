//! Invariant checks shared by the libFuzzer targets in `fuzz_targets/` and by the
//! stable-toolchain replay test in `tests/replay.rs`.
//!
//! Each check takes arbitrary bytes and panics (or aborts, under ASan) when an
//! invariant is broken. Beyond "must not crash", the checks cross-validate the
//! different entry points against each other, so a fuzzer finding an input where
//! two code paths disagree is reported as a failure too. Validity and error codes are also
//! checked against the registry file itself, see [`problems`]. Two functions may report
//! different errors for the same input, as long as each one is true.

use std::collections::BTreeMap;
use std::ffi::{CStr, c_char};
use std::ptr::NonNull;
use std::sync::LazyLock;

use iban_validation_c as c;
use iban_validation_rs::{
    CountrySet, IBAN_MAX_LEN, IBAN_MIN_LEN, Iban, OwnedIban, Separators, ValidationError,
    is_non_registry_country, validate_iban_bytes_print_with,
    validate_iban_bytes_print_with_separators, validate_iban_bytes_with,
    validate_iban_get_numeric_with, validate_iban_str_print_with, validate_iban_str_with,
    validate_iban_with_data_with,
};

#[path = "../../iban_validation_rs/tests/registry_source/mod.rs"]
#[allow(dead_code)] // `Entry::example`
mod registry_source;
use registry_source::{Entry, non_registry_entries, registry_entries};

const SETS: [CountrySet; 2] = [CountrySet::Registry, CountrySet::WithNonRegistry];
/// Same value as the raw-input guard inside `validate_iban_str_print_with`.
const PRINT_RAW_LIMIT: usize = 65;

fn country(s: &str) -> Option<[u8; 2]> {
    s.as_bytes().get(..2)?.try_into().ok()
}

/// The canonical print form: groups of four separated by a single space.
fn print_form(s: &str) -> String {
    s.as_bytes()
        .chunks(4)
        .map(|c| std::str::from_utf8(c).unwrap())
        .collect::<Vec<_>>()
        .join(" ")
}

/// Everything wrong with an IBAN in electronic format: empty exactly when it is valid. This
/// follows the registry file and shares no code with the library.
fn problems(bytes: &[u8], set: CountrySet) -> Vec<ValidationError> {
    use ValidationError::*;
    static REGISTRY: LazyLock<BTreeMap<String, Entry>> = LazyLock::new(registry_entries);
    static NON_REGISTRY: LazyLock<BTreeMap<String, Entry>> = LazyLock::new(non_registry_entries);

    let mut found = Vec::new();
    let code = bytes.get(..2);
    if !code.is_some_and(|cc| cc.iter().all(u8::is_ascii_uppercase)) {
        found.push(MissingCountry);
    }
    let entry = code
        .and_then(|cc| std::str::from_utf8(cc).ok())
        .and_then(|cc| {
            REGISTRY.get(cc).or_else(|| match set {
                CountrySet::Registry => None,
                CountrySet::WithNonRegistry => NON_REGISTRY.get(cc),
            })
        });
    if entry.is_none() {
        found.push(InvalidCountry);
    }
    if entry.is_none_or(|entry| bytes.len() != entry.classes.len() + 4) {
        found.push(InvalidSizeForCountry);
    }
    let check_digits = bytes.get(2..4).unwrap_or_default();
    if matches!(check_digits, b"00" | b"01" | b"99") {
        found.push(InvalidChecksum);
    }
    let bban = bytes.get(4..).unwrap_or_default();
    let fits = |(class, byte): (u8, &u8)| match class {
        b'n' => byte.is_ascii_digit(),
        b'a' => byte.is_ascii_uppercase(),
        _ => byte.is_ascii_alphanumeric(),
    };
    if !check_digits.iter().all(u8::is_ascii_digit)
        || entry.is_some_and(|entry| !entry.classes.bytes().zip(bban).all(fits))
    {
        found.push(StructureIncorrectForCountry);
    }
    // Only meaningful, and only allowed, when everything else is correct.
    if found.is_empty() {
        let remainder = bban.iter().chain(&bytes[..4]).fold(0, |acc, &byte| {
            let value = (byte as char).to_digit(36).unwrap();
            (acc * if value < 10 { 10 } else { 100 } + value) % 97
        });
        if remainder != 1 {
            found.push(ModuloIncorrect);
        }
    }
    found
}

fn without_spaces(bytes: &[u8]) -> Vec<u8> {
    bytes.iter().copied().filter(|&b| b != b' ').collect()
}

fn without_separators(bytes: &[u8]) -> Vec<u8> {
    let kept = |b: &u8| !matches!(b, b' ' | b'-');
    bytes.iter().copied().filter(kept).collect()
}

/// Checks a result against [`problems`]: valid when there are none, otherwise one of them.
fn check_result<T>(result: Result<T, ValidationError>, problems: &[ValidationError], input: &[u8]) {
    match result {
        Ok(_) => assert!(problems.is_empty(), "accepted {input:?}: {problems:?}"),
        Err(e) => assert!(problems.contains(&e), "{e:?} for {input:?}: {problems:?}"),
    }
}

/// Same as [`check_result`], for a status code of the C API.
fn check_code(code: i32, problems: &[ValidationError], input: &[u8]) {
    use ValidationError::*;
    let result = match code {
        1 => Ok(()),
        // `Invalid`, for input that is not UTF-8 or by `iban_get_view`: gone in 1.0.
        0 => return assert!(!problems.is_empty(), "{input:?}"),
        -2 => Err(MissingCountry),
        -3 => Err(InvalidCountry),
        -4 => Err(StructureIncorrectForCountry),
        -5 => Err(InvalidSizeForCountry),
        -6 => Err(ModuloIncorrect),
        -7 => Err(InvalidChecksum),
        _ => panic!("unexpected code {code} for {input:?}"),
    };
    check_result(result, problems, input);
}

/// Checks the pure Rust API of `iban_validation_rs` on arbitrary bytes.
pub fn check_rust_api(data: &[u8]) {
    for set in SETS {
        check_result(
            validate_iban_bytes_with(data, set),
            &problems(data, set),
            data,
        );
        let compact = without_spaces(data);
        let print = validate_iban_bytes_print_with(data, set);
        let spaces = validate_iban_bytes_print_with_separators(data, set, Separators::Spaces);
        assert_eq!(spaces, print, "{data:?}");
        if data.len() <= PRINT_RAW_LIMIT {
            check_result(print, &problems(&compact, set), data);
        } else {
            assert!(print.is_err(), "{data:?}");
        }
        let dashes =
            validate_iban_bytes_print_with_separators(data, set, Separators::SpacesAndDashes);
        if data.len() <= PRINT_RAW_LIMIT {
            check_result(dashes, &problems(&without_separators(data), set), data);
        } else {
            assert!(dashes.is_err(), "{data:?}");
        }
    }

    let Ok(s) = std::str::from_utf8(data) else {
        return;
    };

    for set in SETS {
        let strict = validate_iban_str_with(s, set);
        assert!(!matches!(strict, Ok(false)), "Ok(false) is never returned");
        let valid = strict.is_ok();
        assert_eq!(
            validate_iban_bytes_with(data, set).map(|_| true),
            strict,
            "bytes vs str disagree: {s:?}"
        );

        let with_data = validate_iban_with_data_with(s, set);
        let numeric = validate_iban_get_numeric_with(s, set);
        let iban = Iban::new_with(s, set);
        assert_eq!(with_data.is_ok(), valid, "with_data disagrees: {s:?}");
        assert_eq!(numeric.is_ok(), valid, "get_numeric disagrees: {s:?}");
        assert_eq!(iban.is_ok(), valid, "Iban::new disagrees: {s:?}");

        // Print format: spaces are ignored, so it must agree with the strict path
        // run on the input with its spaces removed (within the raw-length guard).
        if s.len() <= PRINT_RAW_LIMIT {
            let stripped: String = s.chars().filter(|&ch| ch != ' ').collect();
            let print = validate_iban_str_print_with(s, set);
            let strict = validate_iban_str_with(&stripped, set);
            assert_eq!(
                print.is_ok(),
                strict.is_ok(),
                "print vs strict-on-stripped disagree: {s:?}"
            );
            let modulo = Err(ValidationError::ModuloIncorrect);
            assert_eq!(print == modulo, strict == modulo, "{s:?}");
            let stripped = stripped.as_bytes();
            check_result(print, &problems(stripped, set), stripped);
        }

        if set == CountrySet::Registry {
            // `parse` accepts both formats.
            let parsed = s.parse::<OwnedIban>();
            assert_eq!(parsed.is_ok(), OwnedIban::from_print(s).is_ok(), "{s:?}");
        }

        // The owned type accepts the same input, and keeps it without its separators.
        let owned = OwnedIban::new_with(s, set);
        assert_eq!(owned.as_ref().err(), strict.as_ref().err(), "{s:?}");
        for (separators, compact) in [
            (Separators::Spaces, without_spaces(data)),
            (Separators::SpacesAndDashes, without_separators(data)),
        ] {
            let print = validate_iban_bytes_print_with_separators(data, set, separators);
            let owned = OwnedIban::from_print_with_separators(s, set, separators);
            assert_eq!(owned.is_ok(), print.is_ok(), "{s:?}");
            if let Ok(owned) = owned {
                assert_eq!(owned.as_bytes(), compact, "{s:?}");
            }
        }

        if !valid {
            continue;
        }
        let owned = owned.unwrap();
        assert_eq!(owned.as_str(), s);
        assert_eq!(Ok(owned.as_iban()), iban);
        assert_eq!(owned.bban(), &s[4..]);
        assert_eq!(format!("{owned:#}"), print_form(s));

        let len = s.len();
        assert!((IBAN_MIN_LEN as usize..=IBAN_MAX_LEN as usize).contains(&len));
        assert!(s.bytes().all(|b| b.is_ascii_alphanumeric()), "{s:?}");
        let b = s.as_bytes();
        assert!(
            b[0].is_ascii_uppercase() && b[1].is_ascii_uppercase(),
            "{s:?}"
        );
        assert!(b[2].is_ascii_digit() && b[3].is_ascii_digit(), "{s:?}");
        assert!(!matches!(&b[2..4], b"00" | b"01" | b"99"), "{s:?}");

        let (fields, _) = with_data.unwrap();
        assert_eq!(&fields.ctry_cd, &b[..2]);
        let ranges = (fields.bank_id_range(), fields.branch_id_range());

        let iban = iban.unwrap();
        assert_eq!(iban.get_iban(), s);
        assert_eq!(iban.country_code(), &s[..2]);
        assert_eq!(
            iban.is_non_registry(),
            is_non_registry_country(fields.ctry_cd)
        );
        assert_eq!(iban.bank_id(), ranges.0.map(|r| &s[r]));
        assert_eq!(iban.branch_id(), ranges.1.map(|r| &s[r]));

        // The numeric offsets (used by the C wrapper) and the &str slices (used by
        // Rust/Python/Polars) must describe the same identifiers.
        let (ok, bank_s, bank_e, branch_s, branch_e) = numeric.unwrap();
        assert!(ok);
        for (id, start, end) in [
            (iban.bank_id(), bank_s, bank_e),
            (iban.branch_id(), branch_s, branch_e),
        ] {
            let (start, end) = (start as usize, end as usize);
            match id {
                Some(id) => {
                    assert!(start >= 4 && start < end && end <= len, "{s:?}");
                    assert_eq!(id, &s[start..end], "{s:?}");
                }
                None => assert_eq!((start, end), (0, 0), "{s:?}"),
            }
        }

        let spaced = print_form(s);
        assert!(
            validate_iban_str_print_with(&spaced, set).is_ok(),
            "{spaced:?}"
        );
    }

    // The non-registry set is a strict superset, differing only on its own countries.
    let registry = validate_iban_str_with(s, CountrySet::Registry).is_ok();
    let extended = validate_iban_str_with(s, CountrySet::WithNonRegistry).is_ok();
    if registry {
        assert!(extended, "{s:?}");
        assert!(!is_non_registry_country(country(s).unwrap()), "{s:?}");
    }
    if extended && !registry {
        assert!(is_non_registry_country(country(s).unwrap()), "{s:?}");
    }
}

/// A result struct pre-filled with garbage so that a field the C function forgot
/// to write is detected.
fn poisoned_ex() -> c::IbanValidationResultEx {
    c::IbanValidationResultEx {
        is_valid: true,
        bank_s: 0xA5,
        bank_e: 0xA5,
        branch_s: 0xA5,
        branch_e: 0xA5,
        result_flags: 0xA5A5_A5A5,
    }
}

fn poisoned() -> c::IbanValidationResult {
    c::IbanValidationResult {
        is_valid: true,
        bank_s: 0xA5,
        bank_e: 0xA5,
        branch_s: 0xA5,
        branch_e: 0xA5,
    }
}

/// Never dereferenced unless the C function forgot to overwrite it.
fn poisoned_view() -> c::StringView {
    c::StringView {
        ptr: NonNull::dangling().as_ptr(),
        len: usize::MAX,
    }
}

fn is_empty_view(view: &c::StringView) -> bool {
    view.ptr.is_null() && view.len == 0
}

/// Expected validity of `bytes` as seen by the core library.
fn core_valid(bytes: &[u8], set: CountrySet) -> bool {
    std::str::from_utf8(bytes).is_ok_and(|s| validate_iban_str_with(s, set).is_ok())
}

/// Checks the offsets returned in a short result against the Rust numeric API.
fn check_offsets(bytes: &[u8], set: CountrySet, got: (bool, u8, u8, u8, u8)) {
    let s = std::str::from_utf8(bytes).unwrap();
    let expected = validate_iban_get_numeric_with(s, set).unwrap();
    assert_eq!(got, expected, "{s:?}");
    let (_, bank_s, bank_e, branch_s, branch_e) = got;
    assert!(bank_s <= bank_e && bank_e as usize <= bytes.len());
    assert!(branch_s <= branch_e && branch_e as usize <= bytes.len());
}

/// Checks that a view returned by `iban_get_view*` points inside `buf` at the
/// identifier the Rust API extracts.
unsafe fn check_view(buf: *const c_char, view: &c::StringView, expected: Option<&str>) {
    match expected {
        Some(id) => {
            assert!(!view.ptr.is_null());
            let off = unsafe { view.ptr.offset_from(buf) };
            assert!(off >= 4, "view starts before the BBAN");
            let got = unsafe { std::slice::from_raw_parts(view.ptr as *const u8, view.len) };
            assert_eq!(got, id.as_bytes());
        }
        None => assert!(is_empty_view(view)),
    }
}

/// Checks every `extern "C"` entry point of `iban_validation_c` on arbitrary bytes.
///
/// Inputs are copied into allocations of exactly the right size (no slack, no
/// terminator for the span API) so AddressSanitizer reports any read past the end.
pub fn check_c_ffi(data: &[u8]) {
    // Exactly `data.len()` bytes, not NUL-terminated.
    let span: Box<[u8]> = data.into();
    // Exactly `data.len() + 1` bytes, NUL-terminated (interior NULs truncate it).
    let z: Box<[u8]> = data.iter().copied().chain([0]).collect();
    let zp = z.as_ptr() as *const c_char;
    let nul_len = data.iter().position(|&b| b == 0).unwrap_or(data.len());
    let nul_bytes = &data[..nul_len];
    let nul_str = std::str::from_utf8(nul_bytes).ok();

    // With len == 0 the span API must not dereference the pointer at all.
    let span_ptr: *const c_char = if data.is_empty() {
        NonNull::<c_char>::dangling().as_ptr()
    } else {
        span.as_ptr() as *const c_char
    };

    for (flags, set) in [
        (0u32, CountrySet::Registry),
        (1, CountrySet::WithNonRegistry),
    ] {
        let valid_span = core_valid(data, set);
        let valid_nul = core_valid(nul_bytes, set);
        let problems_span = problems(data, set);
        let problems_nul = problems(nul_bytes, set);

        // Span API: explicit length, no terminator.
        let mut r = poisoned_ex();
        let code = unsafe { c::iban_validate_span_ex(span_ptr, data.len(), flags, &mut r) };
        assert_eq!(code == 1, valid_span, "span_ex {data:?}");
        check_code(code, &problems_span, data);
        assert_eq!(r.is_valid, valid_span, "span_ex result {data:?}");
        if valid_span {
            check_offsets(
                data,
                set,
                (r.is_valid, r.bank_s, r.bank_e, r.branch_s, r.branch_e),
            );
            assert_eq!(
                r.result_flags != 0,
                is_non_registry_country([data[0], data[1]])
            );
        }

        let code = unsafe { c::iban_validate_bytes(span_ptr, data.len(), flags) };
        assert_ne!(code, 0, "bytes {data:?}");
        check_code(code, &problems_span, data);

        let unknown = flags | 0x4;
        let code = unsafe { c::iban_validate_bytes(span_ptr, data.len(), unknown) };
        assert_eq!(code, -9, "bytes, unknown flag {data:?}");
        let code = unsafe { c::iban_validate_print(span_ptr, data.len(), unknown) };
        assert_eq!(code, -9, "print, unknown flag {data:?}");
        assert!(unsafe { c::iban_new_ex(zp, unknown) }.is_null());

        let dashes = flags | c::IBAN_ALLOW_DASHES;
        let code = unsafe { c::iban_validate_bytes(span_ptr, data.len(), dashes) };
        assert_eq!(code, -9, "bytes, dashes {data:?}");
        for (flags, compact) in [
            (flags, without_spaces(data)),
            (dashes, without_separators(data)),
        ] {
            let code = unsafe { c::iban_validate_print(span_ptr, data.len(), flags) };
            if data.len() <= PRINT_RAW_LIMIT {
                check_code(code, &problems(&compact, set), data);
            } else {
                assert_eq!(code, -5, "print {data:?}");
            }
        }

        // NUL-terminated, auto-detected length.
        let mut r = poisoned_ex();
        let code = unsafe { c::iban_validate_short_ex(zp, 0, flags, &mut r) };
        assert_eq!(code == 1, valid_nul, "short_ex {data:?}");
        check_code(code, &problems_nul, nul_bytes);
        assert_eq!(r.is_valid, valid_nul, "short_ex result {data:?}");
        if valid_nul {
            check_offsets(
                nul_bytes,
                set,
                (r.is_valid, r.bank_s, r.bank_e, r.branch_s, r.branch_e),
            );
        }

        // Explicit length over the unterminated buffer (len == 0 would mean "scan").
        if !data.is_empty() {
            let mut r = poisoned_ex();
            let code = unsafe { c::iban_validate_short_ex(span_ptr, data.len(), flags, &mut r) };
            assert_eq!(code == 1, valid_span, "short_ex(len) {data:?}");
            check_code(code, &problems_span, data);
            assert_eq!(r.is_valid, valid_span, "short_ex(len) result {data:?}");
            let code = unsafe { c::iban_validate_optimized_ex(span_ptr, data.len(), flags) };
            assert_eq!(code == 1, valid_span, "optimized_ex(len) {data:?}");
            check_code(code, &problems_span, data);
        }

        let code = unsafe { c::iban_validate_optimized_ex(zp, 0, flags) };
        assert_eq!(code == 1, valid_nul, "optimized_ex {data:?}");
        check_code(code, &problems_nul, nul_bytes);

        let mut view = c::IbanDataViewEx {
            iban: poisoned_view(),
            bank_id: poisoned_view(),
            branch_id: poisoned_view(),
            result_flags: 0xA5A5_A5A5,
        };
        let code = unsafe { c::iban_get_view_ex(zp, flags, &mut view) };
        assert_eq!(code == 1, valid_nul, "get_view_ex {data:?}");
        check_code(code, &problems_nul, nul_bytes);
        if valid_nul {
            let iban = Iban::new_with(nul_str.unwrap(), set).unwrap();
            assert_eq!(view.iban.ptr, zp);
            assert_eq!(view.iban.len, nul_len);
            unsafe {
                check_view(zp, &view.bank_id, iban.bank_id());
                check_view(zp, &view.branch_id, iban.branch_id());
            }
            let non_registry = is_non_registry_country([data[0], data[1]]);
            assert_eq!(view.result_flags != 0, non_registry);
        } else {
            assert!(is_empty_view(&view.iban), "get_view_ex iban {data:?}");
            assert!(is_empty_view(&view.bank_id), "get_view_ex bank {data:?}");
            assert!(
                is_empty_view(&view.branch_id),
                "get_view_ex branch {data:?}"
            );
            assert_eq!(view.result_flags, 0, "get_view_ex flags {data:?}");
        }
    }

    // Registry-only legacy entry points.
    let valid_span = core_valid(data, CountrySet::Registry);
    let valid_nul = core_valid(nul_bytes, CountrySet::Registry);

    let mut r = poisoned();
    let code = unsafe { c::iban_validate_span(span_ptr, data.len(), &mut r) };
    assert_eq!(code == 1, valid_span, "span {data:?}");
    assert_eq!(r.is_valid, valid_span, "span result {data:?}");

    let mut r = poisoned();
    let code = unsafe { c::iban_validate_short(zp, 0, &mut r) };
    assert_eq!(code == 1, valid_nul, "short {data:?}");
    assert_eq!(r.is_valid, valid_nul, "short result {data:?}");
    if valid_nul {
        let s = (r.is_valid, r.bank_s, r.bank_e, r.branch_s, r.branch_e);
        check_offsets(nul_bytes, CountrySet::Registry, s);
    }

    assert_eq!(
        unsafe { c::iban_validate(zp) } == 1,
        valid_nul,
        "validate {data:?}"
    );
    let code = unsafe { c::iban_validate_optimized(zp, 0) };
    assert_eq!(code == 1, valid_nul, "optimized {data:?}");

    let mut view = c::IbanDataView {
        iban: poisoned_view(),
        bank_id: poisoned_view(),
        branch_id: poisoned_view(),
    };
    let code = unsafe { c::iban_get_view(zp, &mut view) };
    assert_eq!(code == 1, valid_nul, "get_view {data:?}");
    let iban = nul_str.and_then(|s| Iban::new(s).ok());
    unsafe {
        check_view(zp, &view.bank_id, iban.as_ref().and_then(|i| i.bank_id()));
        check_view(
            zp,
            &view.branch_id,
            iban.as_ref().and_then(|i| i.branch_id()),
        );
    }
    assert_eq!(is_empty_view(&view.iban), !valid_nul);

    // Owned copies: iban_new succeeds exactly for valid IBANs, and iban_free
    // releases what it returned.
    let owned = unsafe { c::iban_new(zp) };
    assert_eq!(!owned.is_null(), valid_nul, "iban_new {data:?}");
    if !owned.is_null() {
        let iban = Iban::new(nul_str.unwrap()).unwrap();
        let o = unsafe { &*owned };
        let read =
            |p: *mut c_char| (!p.is_null()).then(|| unsafe { CStr::from_ptr(p) }.to_str().unwrap());
        assert_eq!(read(o.iban), Some(iban.get_iban()));
        assert_eq!(read(o.bank_id), iban.bank_id());
        assert_eq!(read(o.branch_id), iban.branch_id());
        unsafe { c::iban_free(owned) };
    }

    let owned = unsafe { c::iban_new_ex(zp, 1) };
    assert_eq!(
        !owned.is_null(),
        core_valid(nul_bytes, CountrySet::WithNonRegistry)
    );
    unsafe { c::iban_free(owned) };

    let expected_nr = nul_str
        .and_then(country)
        .is_some_and(is_non_registry_country);
    assert_eq!(unsafe { c::iban_country_is_non_registry(zp) }, expected_nr);

    // Error messages are static, NUL-terminated, for any code.
    let code = i32::from_le_bytes(std::array::from_fn(|i| data.get(i).copied().unwrap_or(0)));
    for code in [code, -7, -1, 0, 1] {
        let msg = unsafe { CStr::from_ptr(c::iban_error_message(code)) };
        assert!(!msg.to_bytes().is_empty());
    }
}
