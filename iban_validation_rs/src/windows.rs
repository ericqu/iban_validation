//! Validation of an IBAN as one weighted sum, instead of one table lookup per character.
//!
//! Two windows of 16 bytes cover the whole IBAN. They may overlap: a position in both has a
//! weight of 0 in the first one. Each byte is turned into a value with `base`, checked against
//! `max` and multiplied by `weight`, its power of 10 modulo 97.
//!
//! The weights assume that there is no letter where the registry accepts both digits and letters
//! (class `C`), as a letter is two digits long and moves all the characters before it. Such an
//! IBAN is not decided here, nor is one with a wrong character: see [`check`].

use crate::{CharClass, IbanFields};

const SIZE: usize = 16;

#[derive(Clone, Copy)]
pub(crate) struct Window {
    base: [u8; SIZE],
    max: [u8; SIZE],
    weight: [u8; SIZE],
}

/// How to check the IBANs of one country.
#[derive(Clone, Copy)]
pub(crate) struct Windows {
    first: Window,
    last: Window,
    /// What does not depend on the input: the country code, and 10 for each expected letter.
    constant: u32,
}

/// The first window skips the first character, which the country lookup checked already, so
/// that the two windows are enough for 33 characters. Not for 16: nothing would be left to read.
const fn first_start(len: usize) -> usize {
    if len > SIZE { 1 } else { 0 }
}

pub(crate) const fn generate<const N: usize>(definitions: &[IbanFields; N]) -> [Windows; N] {
    // Every byte is accepted and counts for nothing.
    const IGNORED: Window = Window {
        base: [0; SIZE],
        max: [u8::MAX; SIZE],
        weight: [0; SIZE],
    };
    let mut all = [Windows {
        first: IGNORED,
        last: IGNORED,
        constant: 0,
    }; N];
    let mut country = 0;
    while country < N {
        let fields = &definitions[country];
        let len = fields.bban_structure.len() + 4;
        assert!(len <= 2 * SIZE + 1, "two windows do not cover this length");
        let letters =
            (fields.ctry_cd[0] - b'A' + 10) as u32 * 100 + (fields.ctry_cd[1] - b'A' + 10) as u32;
        let mut constant = letters * 100;
        // The BBAN is followed by 6 digits: country code and check digits. 10^6 mod 97 = 27.
        let mut weight = 27;
        let mut position = len;
        while len >= SIZE && position > 2 {
            position -= 1;
            let (letter, position_weight) = match position {
                2 => (false, 10),
                3 => (false, 1),
                _ => {
                    let letter = matches!(fields.bban_structure[position - 4], CharClass::A);
                    let current = weight;
                    weight = weight * if letter { 100 } else { 10 } % 97;
                    (letter, current)
                }
            };
            let (window, i) = if position >= len - SIZE {
                (&mut all[country].last, position - (len - SIZE))
            } else {
                (&mut all[country].first, position - first_start(len))
            };
            window.weight[i] = position_weight as u8;
            (window.base[i], window.max[i]) = if letter { (b'A', 25) } else { (b'0', 9) };
            if letter {
                constant += 10 * position_weight;
            }
        }
        all[country].constant = constant % 97;
        country += 1;
    }
    all
}

/// Whether the checksum is right, or `None` when this cannot tell: a wrong character, a letter
/// in a `C` position, or fewer than 16 characters. `iban` must have the length of its country.
#[inline(always)]
pub(crate) fn check(iban: &[u8], windows: &Windows) -> Option<bool> {
    // The sum needs SIMD to be worth it. WebAssembly has none unless it is asked for, and an IBAN
    // that the table walk then has to decide would take up to 1.7 times longer.
    if cfg!(all(target_family = "wasm", not(target_feature = "simd128"))) {
        return None;
    }
    let last = iban.last_chunk::<SIZE>()?;
    let first = iban.get(first_start(iban.len())..)?.first_chunk::<SIZE>()?;
    let sum = weighted_sum(first, last, windows)?;
    Some((sum + windows.constant) % 97 == 1)
}

/// Plain loops of a fixed size, which the compiler can vectorize. The sum is at most 32 * 25 * 96.
#[inline(always)]
fn weighted_sum(first: &[u8; SIZE], last: &[u8; SIZE], windows: &Windows) -> Option<u32> {
    let window = |bytes: &[u8; SIZE], window: &Window| {
        let (mut sum, mut bad) = (0u16, false);
        for i in 0..SIZE {
            let value = bytes[i].wrapping_sub(window.base[i]);
            bad |= value > window.max[i];
            // Overflows only with a wrong character, and the sum is not used then.
            sum = sum.wrapping_add(value as u16 * window.weight[i] as u16);
        }
        (sum as u32, bad)
    };
    let (sum_first, bad_first) = window(first, &windows.first);
    let (sum_last, bad_last) = window(last, &windows.last);
    (!(bad_first | bad_last)).then_some(sum_first + sum_last)
}
