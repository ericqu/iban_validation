// Auto-generated from iban_validation_preprocess/pre_process_registry.py, do not edit manually
use crate::CharClass::{A, C, N};
use crate::IbanFields;

/// Version of the SWIFT IBAN registry the country data comes from.
pub const REGISTRY_VERSION: u32 = 103;

pub const IBAN_MIN_LEN: u8 = 15;
pub const IBAN_MAX_LEN: u8 = 33;

pub static IBAN_DEFINITIONS: [IbanFields; 105] = [
    IbanFields {
        ctry_cd: [65, 68], // "AD" 24 characters
        bank_id_pos_s: Some(1),
        bank_id_pos_e: Some(4),
        branch_id_pos_s: Some(5),
        branch_id_pos_e: Some(8),
        bban_structure: &[N, N, N, N, N, N, N, N, C, C, C, C, C, C, C, C, C, C, C, C],
    },
    IbanFields {
        ctry_cd: [65, 69], // "AE" 23 characters
        bank_id_pos_s: Some(1),
        bank_id_pos_e: Some(3),
        branch_id_pos_s: None,
        branch_id_pos_e: None,
        bban_structure: &[N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N],
    },
    IbanFields {
        ctry_cd: [65, 76], // "AL" 28 characters
        bank_id_pos_s: Some(1),
        bank_id_pos_e: Some(3),
        branch_id_pos_s: Some(4),
        branch_id_pos_e: Some(8),
        bban_structure: &[
            N, N, N, N, N, N, N, N, C, C, C, C, C, C, C, C, C, C, C, C, C, C, C, C,
        ],
    },
    IbanFields {
        ctry_cd: [65, 84], // "AT" 20 characters
        bank_id_pos_s: Some(1),
        bank_id_pos_e: Some(5),
        branch_id_pos_s: None,
        branch_id_pos_e: None,
        bban_structure: &[N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N],
    },
    IbanFields {
        ctry_cd: [65, 90], // "AZ" 28 characters
        bank_id_pos_s: Some(1),
        bank_id_pos_e: Some(4),
        branch_id_pos_s: None,
        branch_id_pos_e: None,
        bban_structure: &[
            A, A, A, A, C, C, C, C, C, C, C, C, C, C, C, C, C, C, C, C, C, C, C, C,
        ],
    },
    IbanFields {
        ctry_cd: [66, 65], // "BA" 20 characters
        bank_id_pos_s: Some(1),
        bank_id_pos_e: Some(3),
        branch_id_pos_s: Some(4),
        branch_id_pos_e: Some(6),
        bban_structure: &[N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N],
    },
    IbanFields {
        ctry_cd: [66, 69], // "BE" 16 characters
        bank_id_pos_s: Some(1),
        bank_id_pos_e: Some(3),
        branch_id_pos_s: None,
        branch_id_pos_e: None,
        bban_structure: &[N, N, N, N, N, N, N, N, N, N, N, N],
    },
    IbanFields {
        ctry_cd: [66, 71], // "BG" 22 characters
        bank_id_pos_s: Some(1),
        bank_id_pos_e: Some(4),
        branch_id_pos_s: Some(5),
        branch_id_pos_e: Some(8),
        bban_structure: &[A, A, A, A, N, N, N, N, N, N, C, C, C, C, C, C, C, C],
    },
    IbanFields {
        ctry_cd: [66, 72], // "BH" 22 characters
        bank_id_pos_s: Some(1),
        bank_id_pos_e: Some(4),
        branch_id_pos_s: None,
        branch_id_pos_e: None,
        bban_structure: &[A, A, A, A, C, C, C, C, C, C, C, C, C, C, C, C, C, C],
    },
    IbanFields {
        ctry_cd: [66, 73], // "BI" 27 characters
        bank_id_pos_s: Some(1),
        bank_id_pos_e: Some(5),
        branch_id_pos_s: Some(6),
        branch_id_pos_e: Some(10),
        bban_structure: &[
            N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N,
        ],
    },
    IbanFields {
        ctry_cd: [66, 82], // "BR" 29 characters
        bank_id_pos_s: Some(1),
        bank_id_pos_e: Some(8),
        branch_id_pos_s: Some(9),
        branch_id_pos_e: Some(13),
        bban_structure: &[
            C, C, C, C, C, C, C, C, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, C, C,
        ],
    },
    IbanFields {
        ctry_cd: [66, 89], // "BY" 28 characters
        bank_id_pos_s: Some(1),
        bank_id_pos_e: Some(4),
        branch_id_pos_s: None,
        branch_id_pos_e: None,
        bban_structure: &[
            C, C, C, C, N, N, N, N, C, C, C, C, C, C, C, C, C, C, C, C, C, C, C, C,
        ],
    },
    IbanFields {
        ctry_cd: [67, 72], // "CH" 21 characters
        bank_id_pos_s: Some(1),
        bank_id_pos_e: Some(5),
        branch_id_pos_s: None,
        branch_id_pos_e: None,
        bban_structure: &[N, N, N, N, N, C, C, C, C, C, C, C, C, C, C, C, C],
    },
    IbanFields {
        ctry_cd: [67, 82], // "CR" 22 characters
        bank_id_pos_s: Some(1),
        bank_id_pos_e: Some(4),
        branch_id_pos_s: None,
        branch_id_pos_e: None,
        bban_structure: &[N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N],
    },
    IbanFields {
        ctry_cd: [67, 89], // "CY" 28 characters
        bank_id_pos_s: Some(1),
        bank_id_pos_e: Some(3),
        branch_id_pos_s: Some(4),
        branch_id_pos_e: Some(8),
        bban_structure: &[
            N, N, N, N, N, N, N, N, C, C, C, C, C, C, C, C, C, C, C, C, C, C, C, C,
        ],
    },
    IbanFields {
        ctry_cd: [67, 90], // "CZ" 24 characters
        bank_id_pos_s: Some(1),
        bank_id_pos_e: Some(4),
        branch_id_pos_s: None,
        branch_id_pos_e: None,
        bban_structure: &[N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N],
    },
    IbanFields {
        ctry_cd: [68, 69], // "DE" 22 characters
        bank_id_pos_s: Some(1),
        bank_id_pos_e: Some(8),
        branch_id_pos_s: None,
        branch_id_pos_e: None,
        bban_structure: &[N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N],
    },
    IbanFields {
        ctry_cd: [68, 74], // "DJ" 27 characters
        bank_id_pos_s: Some(1),
        bank_id_pos_e: Some(5),
        branch_id_pos_s: Some(6),
        branch_id_pos_e: Some(10),
        bban_structure: &[
            N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N,
        ],
    },
    IbanFields {
        ctry_cd: [68, 75], // "DK" 18 characters
        bank_id_pos_s: Some(1),
        bank_id_pos_e: Some(4),
        branch_id_pos_s: None,
        branch_id_pos_e: None,
        bban_structure: &[N, N, N, N, N, N, N, N, N, N, N, N, N, N],
    },
    IbanFields {
        ctry_cd: [68, 79], // "DO" 28 characters
        bank_id_pos_s: Some(1),
        bank_id_pos_e: Some(4),
        branch_id_pos_s: None,
        branch_id_pos_e: None,
        bban_structure: &[
            C, C, C, C, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N,
        ],
    },
    IbanFields {
        ctry_cd: [69, 69], // "EE" 20 characters
        bank_id_pos_s: Some(1),
        bank_id_pos_e: Some(2),
        branch_id_pos_s: None,
        branch_id_pos_e: None,
        bban_structure: &[N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N],
    },
    IbanFields {
        ctry_cd: [69, 71], // "EG" 29 characters
        bank_id_pos_s: Some(1),
        bank_id_pos_e: Some(4),
        branch_id_pos_s: Some(5),
        branch_id_pos_e: Some(8),
        bban_structure: &[
            N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N,
        ],
    },
    IbanFields {
        ctry_cd: [69, 83], // "ES" 24 characters
        bank_id_pos_s: Some(1),
        bank_id_pos_e: Some(4),
        branch_id_pos_s: Some(5),
        branch_id_pos_e: Some(8),
        bban_structure: &[N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N],
    },
    IbanFields {
        ctry_cd: [70, 73], // "FI" 18 characters
        bank_id_pos_s: Some(1),
        bank_id_pos_e: Some(3),
        branch_id_pos_s: None,
        branch_id_pos_e: None,
        bban_structure: &[N, N, N, N, N, N, N, N, N, N, N, N, N, N],
    },
    IbanFields {
        ctry_cd: [65, 88], // "AX" 18 characters
        bank_id_pos_s: Some(1),
        bank_id_pos_e: Some(3),
        branch_id_pos_s: None,
        branch_id_pos_e: None,
        bban_structure: &[N, N, N, N, N, N, N, N, N, N, N, N, N, N],
    },
    IbanFields {
        ctry_cd: [70, 75], // "FK" 18 characters
        bank_id_pos_s: Some(1),
        bank_id_pos_e: Some(2),
        branch_id_pos_s: None,
        branch_id_pos_e: None,
        bban_structure: &[A, A, N, N, N, N, N, N, N, N, N, N, N, N],
    },
    IbanFields {
        ctry_cd: [70, 79], // "FO" 18 characters
        bank_id_pos_s: Some(1),
        bank_id_pos_e: Some(4),
        branch_id_pos_s: None,
        branch_id_pos_e: None,
        bban_structure: &[N, N, N, N, N, N, N, N, N, N, N, N, N, N],
    },
    IbanFields {
        ctry_cd: [70, 82], // "FR" 27 characters
        bank_id_pos_s: Some(1),
        bank_id_pos_e: Some(5),
        branch_id_pos_s: None,
        branch_id_pos_e: None,
        bban_structure: &[
            N, N, N, N, N, N, N, N, N, N, C, C, C, C, C, C, C, C, C, C, C, N, N,
        ],
    },
    IbanFields {
        ctry_cd: [71, 70], // "GF" 27 characters
        bank_id_pos_s: Some(1),
        bank_id_pos_e: Some(5),
        branch_id_pos_s: None,
        branch_id_pos_e: None,
        bban_structure: &[
            N, N, N, N, N, N, N, N, N, N, C, C, C, C, C, C, C, C, C, C, C, N, N,
        ],
    },
    IbanFields {
        ctry_cd: [71, 80], // "GP" 27 characters
        bank_id_pos_s: Some(1),
        bank_id_pos_e: Some(5),
        branch_id_pos_s: None,
        branch_id_pos_e: None,
        bban_structure: &[
            N, N, N, N, N, N, N, N, N, N, C, C, C, C, C, C, C, C, C, C, C, N, N,
        ],
    },
    IbanFields {
        ctry_cd: [77, 81], // "MQ" 27 characters
        bank_id_pos_s: Some(1),
        bank_id_pos_e: Some(5),
        branch_id_pos_s: None,
        branch_id_pos_e: None,
        bban_structure: &[
            N, N, N, N, N, N, N, N, N, N, C, C, C, C, C, C, C, C, C, C, C, N, N,
        ],
    },
    IbanFields {
        ctry_cd: [82, 69], // "RE" 27 characters
        bank_id_pos_s: Some(1),
        bank_id_pos_e: Some(5),
        branch_id_pos_s: None,
        branch_id_pos_e: None,
        bban_structure: &[
            N, N, N, N, N, N, N, N, N, N, C, C, C, C, C, C, C, C, C, C, C, N, N,
        ],
    },
    IbanFields {
        ctry_cd: [80, 70], // "PF" 27 characters
        bank_id_pos_s: Some(1),
        bank_id_pos_e: Some(5),
        branch_id_pos_s: None,
        branch_id_pos_e: None,
        bban_structure: &[
            N, N, N, N, N, N, N, N, N, N, C, C, C, C, C, C, C, C, C, C, C, N, N,
        ],
    },
    IbanFields {
        ctry_cd: [84, 70], // "TF" 27 characters
        bank_id_pos_s: Some(1),
        bank_id_pos_e: Some(5),
        branch_id_pos_s: None,
        branch_id_pos_e: None,
        bban_structure: &[
            N, N, N, N, N, N, N, N, N, N, C, C, C, C, C, C, C, C, C, C, C, N, N,
        ],
    },
    IbanFields {
        ctry_cd: [89, 84], // "YT" 27 characters
        bank_id_pos_s: Some(1),
        bank_id_pos_e: Some(5),
        branch_id_pos_s: None,
        branch_id_pos_e: None,
        bban_structure: &[
            N, N, N, N, N, N, N, N, N, N, C, C, C, C, C, C, C, C, C, C, C, N, N,
        ],
    },
    IbanFields {
        ctry_cd: [78, 67], // "NC" 27 characters
        bank_id_pos_s: Some(1),
        bank_id_pos_e: Some(5),
        branch_id_pos_s: None,
        branch_id_pos_e: None,
        bban_structure: &[
            N, N, N, N, N, N, N, N, N, N, C, C, C, C, C, C, C, C, C, C, C, N, N,
        ],
    },
    IbanFields {
        ctry_cd: [66, 76], // "BL" 27 characters
        bank_id_pos_s: Some(1),
        bank_id_pos_e: Some(5),
        branch_id_pos_s: None,
        branch_id_pos_e: None,
        bban_structure: &[
            N, N, N, N, N, N, N, N, N, N, C, C, C, C, C, C, C, C, C, C, C, N, N,
        ],
    },
    IbanFields {
        ctry_cd: [77, 70], // "MF" 27 characters
        bank_id_pos_s: Some(1),
        bank_id_pos_e: Some(5),
        branch_id_pos_s: None,
        branch_id_pos_e: None,
        bban_structure: &[
            N, N, N, N, N, N, N, N, N, N, C, C, C, C, C, C, C, C, C, C, C, N, N,
        ],
    },
    IbanFields {
        ctry_cd: [80, 77], // "PM" 27 characters
        bank_id_pos_s: Some(1),
        bank_id_pos_e: Some(5),
        branch_id_pos_s: None,
        branch_id_pos_e: None,
        bban_structure: &[
            N, N, N, N, N, N, N, N, N, N, C, C, C, C, C, C, C, C, C, C, C, N, N,
        ],
    },
    IbanFields {
        ctry_cd: [87, 70], // "WF" 27 characters
        bank_id_pos_s: Some(1),
        bank_id_pos_e: Some(5),
        branch_id_pos_s: None,
        branch_id_pos_e: None,
        bban_structure: &[
            N, N, N, N, N, N, N, N, N, N, C, C, C, C, C, C, C, C, C, C, C, N, N,
        ],
    },
    IbanFields {
        ctry_cd: [71, 66], // "GB" 22 characters
        bank_id_pos_s: Some(1),
        bank_id_pos_e: Some(4),
        branch_id_pos_s: Some(5),
        branch_id_pos_e: Some(10),
        bban_structure: &[A, A, A, A, N, N, N, N, N, N, N, N, N, N, N, N, N, N],
    },
    IbanFields {
        ctry_cd: [73, 77], // "IM" 22 characters
        bank_id_pos_s: Some(1),
        bank_id_pos_e: Some(4),
        branch_id_pos_s: Some(5),
        branch_id_pos_e: Some(10),
        bban_structure: &[A, A, A, A, N, N, N, N, N, N, N, N, N, N, N, N, N, N],
    },
    IbanFields {
        ctry_cd: [74, 69], // "JE" 22 characters
        bank_id_pos_s: Some(1),
        bank_id_pos_e: Some(4),
        branch_id_pos_s: Some(5),
        branch_id_pos_e: Some(10),
        bban_structure: &[A, A, A, A, N, N, N, N, N, N, N, N, N, N, N, N, N, N],
    },
    IbanFields {
        ctry_cd: [71, 71], // "GG" 22 characters
        bank_id_pos_s: Some(1),
        bank_id_pos_e: Some(4),
        branch_id_pos_s: Some(5),
        branch_id_pos_e: Some(10),
        bban_structure: &[A, A, A, A, N, N, N, N, N, N, N, N, N, N, N, N, N, N],
    },
    IbanFields {
        ctry_cd: [71, 69], // "GE" 22 characters
        bank_id_pos_s: Some(1),
        bank_id_pos_e: Some(2),
        branch_id_pos_s: None,
        branch_id_pos_e: None,
        bban_structure: &[A, A, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N],
    },
    IbanFields {
        ctry_cd: [71, 73], // "GI" 23 characters
        bank_id_pos_s: Some(1),
        bank_id_pos_e: Some(4),
        branch_id_pos_s: None,
        branch_id_pos_e: None,
        bban_structure: &[A, A, A, A, C, C, C, C, C, C, C, C, C, C, C, C, C, C, C],
    },
    IbanFields {
        ctry_cd: [71, 76], // "GL" 18 characters
        bank_id_pos_s: Some(1),
        bank_id_pos_e: Some(4),
        branch_id_pos_s: None,
        branch_id_pos_e: None,
        bban_structure: &[N, N, N, N, N, N, N, N, N, N, N, N, N, N],
    },
    IbanFields {
        ctry_cd: [71, 82], // "GR" 27 characters
        bank_id_pos_s: Some(1),
        bank_id_pos_e: Some(3),
        branch_id_pos_s: Some(4),
        branch_id_pos_e: Some(7),
        bban_structure: &[
            N, N, N, N, N, N, N, C, C, C, C, C, C, C, C, C, C, C, C, C, C, C, C,
        ],
    },
    IbanFields {
        ctry_cd: [71, 84], // "GT" 28 characters
        bank_id_pos_s: Some(1),
        bank_id_pos_e: Some(4),
        branch_id_pos_s: None,
        branch_id_pos_e: None,
        bban_structure: &[
            C, C, C, C, C, C, C, C, C, C, C, C, C, C, C, C, C, C, C, C, C, C, C, C,
        ],
    },
    IbanFields {
        ctry_cd: [72, 78], // "HN" 28 characters
        bank_id_pos_s: Some(1),
        bank_id_pos_e: Some(4),
        branch_id_pos_s: None,
        branch_id_pos_e: None,
        bban_structure: &[
            A, A, A, A, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N,
        ],
    },
    IbanFields {
        ctry_cd: [72, 82], // "HR" 21 characters
        bank_id_pos_s: Some(1),
        bank_id_pos_e: Some(7),
        branch_id_pos_s: None,
        branch_id_pos_e: None,
        bban_structure: &[N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N],
    },
    IbanFields {
        ctry_cd: [72, 85], // "HU" 28 characters
        bank_id_pos_s: Some(1),
        bank_id_pos_e: Some(3),
        branch_id_pos_s: Some(4),
        branch_id_pos_e: Some(7),
        bban_structure: &[
            N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N,
        ],
    },
    IbanFields {
        ctry_cd: [73, 69], // "IE" 22 characters
        bank_id_pos_s: Some(1),
        bank_id_pos_e: Some(4),
        branch_id_pos_s: Some(5),
        branch_id_pos_e: Some(10),
        bban_structure: &[A, A, A, A, N, N, N, N, N, N, N, N, N, N, N, N, N, N],
    },
    IbanFields {
        ctry_cd: [73, 76], // "IL" 23 characters
        bank_id_pos_s: Some(1),
        bank_id_pos_e: Some(3),
        branch_id_pos_s: Some(4),
        branch_id_pos_e: Some(6),
        bban_structure: &[N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N],
    },
    IbanFields {
        ctry_cd: [73, 81], // "IQ" 23 characters
        bank_id_pos_s: Some(1),
        bank_id_pos_e: Some(4),
        branch_id_pos_s: Some(5),
        branch_id_pos_e: Some(7),
        bban_structure: &[A, A, A, A, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N],
    },
    IbanFields {
        ctry_cd: [73, 83], // "IS" 26 characters
        bank_id_pos_s: Some(1),
        bank_id_pos_e: Some(2),
        branch_id_pos_s: Some(3),
        branch_id_pos_e: Some(4),
        bban_structure: &[
            N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N,
        ],
    },
    IbanFields {
        ctry_cd: [73, 84], // "IT" 27 characters
        bank_id_pos_s: Some(2),
        bank_id_pos_e: Some(6),
        branch_id_pos_s: Some(7),
        branch_id_pos_e: Some(11),
        bban_structure: &[
            A, N, N, N, N, N, N, N, N, N, N, C, C, C, C, C, C, C, C, C, C, C, C,
        ],
    },
    IbanFields {
        ctry_cd: [74, 79], // "JO" 30 characters
        bank_id_pos_s: Some(1),
        bank_id_pos_e: Some(4),
        branch_id_pos_s: Some(5),
        branch_id_pos_e: Some(8),
        bban_structure: &[
            A, A, A, A, N, N, N, N, C, C, C, C, C, C, C, C, C, C, C, C, C, C, C, C, C, C,
        ],
    },
    IbanFields {
        ctry_cd: [75, 87], // "KW" 30 characters
        bank_id_pos_s: Some(1),
        bank_id_pos_e: Some(4),
        branch_id_pos_s: None,
        branch_id_pos_e: None,
        bban_structure: &[
            A, A, A, A, C, C, C, C, C, C, C, C, C, C, C, C, C, C, C, C, C, C, C, C, C, C,
        ],
    },
    IbanFields {
        ctry_cd: [75, 90], // "KZ" 20 characters
        bank_id_pos_s: Some(1),
        bank_id_pos_e: Some(3),
        branch_id_pos_s: None,
        branch_id_pos_e: None,
        bban_structure: &[N, N, N, C, C, C, C, C, C, C, C, C, C, C, C, C],
    },
    IbanFields {
        ctry_cd: [76, 66], // "LB" 28 characters
        bank_id_pos_s: Some(1),
        bank_id_pos_e: Some(4),
        branch_id_pos_s: None,
        branch_id_pos_e: None,
        bban_structure: &[
            N, N, N, N, C, C, C, C, C, C, C, C, C, C, C, C, C, C, C, C, C, C, C, C,
        ],
    },
    IbanFields {
        ctry_cd: [76, 67], // "LC" 32 characters
        bank_id_pos_s: Some(1),
        bank_id_pos_e: Some(4),
        branch_id_pos_s: None,
        branch_id_pos_e: None,
        bban_structure: &[
            A, A, A, A, C, C, C, C, C, C, C, C, C, C, C, C, C, C, C, C, C, C, C, C, C, C, C, C,
        ],
    },
    IbanFields {
        ctry_cd: [76, 73], // "LI" 21 characters
        bank_id_pos_s: Some(1),
        bank_id_pos_e: Some(5),
        branch_id_pos_s: None,
        branch_id_pos_e: None,
        bban_structure: &[N, N, N, N, N, C, C, C, C, C, C, C, C, C, C, C, C],
    },
    IbanFields {
        ctry_cd: [76, 84], // "LT" 20 characters
        bank_id_pos_s: Some(1),
        bank_id_pos_e: Some(5),
        branch_id_pos_s: None,
        branch_id_pos_e: None,
        bban_structure: &[N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N],
    },
    IbanFields {
        ctry_cd: [76, 85], // "LU" 20 characters
        bank_id_pos_s: Some(1),
        bank_id_pos_e: Some(3),
        branch_id_pos_s: None,
        branch_id_pos_e: None,
        bban_structure: &[N, N, N, C, C, C, C, C, C, C, C, C, C, C, C, C],
    },
    IbanFields {
        ctry_cd: [76, 86], // "LV" 21 characters
        bank_id_pos_s: Some(1),
        bank_id_pos_e: Some(4),
        branch_id_pos_s: None,
        branch_id_pos_e: None,
        bban_structure: &[A, A, A, A, C, C, C, C, C, C, C, C, C, C, C, C, C],
    },
    IbanFields {
        ctry_cd: [76, 89], // "LY" 25 characters
        bank_id_pos_s: Some(1),
        bank_id_pos_e: Some(3),
        branch_id_pos_s: Some(4),
        branch_id_pos_e: Some(6),
        bban_structure: &[
            N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N,
        ],
    },
    IbanFields {
        ctry_cd: [77, 67], // "MC" 27 characters
        bank_id_pos_s: Some(1),
        bank_id_pos_e: Some(5),
        branch_id_pos_s: Some(6),
        branch_id_pos_e: Some(10),
        bban_structure: &[
            N, N, N, N, N, N, N, N, N, N, C, C, C, C, C, C, C, C, C, C, C, N, N,
        ],
    },
    IbanFields {
        ctry_cd: [77, 68], // "MD" 24 characters
        bank_id_pos_s: Some(1),
        bank_id_pos_e: Some(2),
        branch_id_pos_s: None,
        branch_id_pos_e: None,
        bban_structure: &[C, C, C, C, C, C, C, C, C, C, C, C, C, C, C, C, C, C, C, C],
    },
    IbanFields {
        ctry_cd: [77, 69], // "ME" 22 characters
        bank_id_pos_s: Some(1),
        bank_id_pos_e: Some(3),
        branch_id_pos_s: None,
        branch_id_pos_e: None,
        bban_structure: &[N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N],
    },
    IbanFields {
        ctry_cd: [77, 75], // "MK" 19 characters
        bank_id_pos_s: Some(1),
        bank_id_pos_e: Some(3),
        branch_id_pos_s: None,
        branch_id_pos_e: None,
        bban_structure: &[N, N, N, C, C, C, C, C, C, C, C, C, C, N, N],
    },
    IbanFields {
        ctry_cd: [77, 78], // "MN" 20 characters
        bank_id_pos_s: Some(1),
        bank_id_pos_e: Some(4),
        branch_id_pos_s: None,
        branch_id_pos_e: None,
        bban_structure: &[N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N],
    },
    IbanFields {
        ctry_cd: [77, 82], // "MR" 27 characters
        bank_id_pos_s: Some(1),
        bank_id_pos_e: Some(5),
        branch_id_pos_s: Some(6),
        branch_id_pos_e: Some(10),
        bban_structure: &[
            N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N,
        ],
    },
    IbanFields {
        ctry_cd: [77, 84], // "MT" 31 characters
        bank_id_pos_s: Some(1),
        bank_id_pos_e: Some(4),
        branch_id_pos_s: Some(5),
        branch_id_pos_e: Some(9),
        bban_structure: &[
            A, A, A, A, N, N, N, N, N, C, C, C, C, C, C, C, C, C, C, C, C, C, C, C, C, C, C,
        ],
    },
    IbanFields {
        ctry_cd: [77, 85], // "MU" 30 characters
        bank_id_pos_s: Some(1),
        bank_id_pos_e: Some(6),
        branch_id_pos_s: Some(7),
        branch_id_pos_e: Some(8),
        bban_structure: &[
            A, A, A, A, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, A, A, A,
        ],
    },
    IbanFields {
        ctry_cd: [78, 73], // "NI" 28 characters
        bank_id_pos_s: Some(1),
        bank_id_pos_e: Some(4),
        branch_id_pos_s: None,
        branch_id_pos_e: None,
        bban_structure: &[
            A, A, A, A, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N,
        ],
    },
    IbanFields {
        ctry_cd: [78, 76], // "NL" 18 characters
        bank_id_pos_s: Some(1),
        bank_id_pos_e: Some(4),
        branch_id_pos_s: None,
        branch_id_pos_e: None,
        bban_structure: &[A, A, A, A, N, N, N, N, N, N, N, N, N, N],
    },
    IbanFields {
        ctry_cd: [78, 79], // "NO" 15 characters
        bank_id_pos_s: Some(1),
        bank_id_pos_e: Some(4),
        branch_id_pos_s: None,
        branch_id_pos_e: None,
        bban_structure: &[N, N, N, N, N, N, N, N, N, N, N],
    },
    IbanFields {
        ctry_cd: [79, 77], // "OM" 23 characters
        bank_id_pos_s: Some(1),
        bank_id_pos_e: Some(3),
        branch_id_pos_s: None,
        branch_id_pos_e: None,
        bban_structure: &[N, N, N, C, C, C, C, C, C, C, C, C, C, C, C, C, C, C, C],
    },
    IbanFields {
        ctry_cd: [80, 75], // "PK" 24 characters
        bank_id_pos_s: Some(1),
        bank_id_pos_e: Some(4),
        branch_id_pos_s: None,
        branch_id_pos_e: None,
        bban_structure: &[A, A, A, A, C, C, C, C, C, C, C, C, C, C, C, C, C, C, C, C],
    },
    IbanFields {
        ctry_cd: [80, 76], // "PL" 28 characters
        bank_id_pos_s: Some(1),
        bank_id_pos_e: Some(8),
        branch_id_pos_s: None,
        branch_id_pos_e: None,
        bban_structure: &[
            N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N,
        ],
    },
    IbanFields {
        ctry_cd: [80, 83], // "PS" 29 characters
        bank_id_pos_s: Some(1),
        bank_id_pos_e: Some(4),
        branch_id_pos_s: None,
        branch_id_pos_e: None,
        bban_structure: &[
            A, A, A, A, C, C, C, C, C, C, C, C, C, C, C, C, C, C, C, C, C, C, C, C, C,
        ],
    },
    IbanFields {
        ctry_cd: [80, 84], // "PT" 25 characters
        bank_id_pos_s: Some(1),
        bank_id_pos_e: Some(4),
        branch_id_pos_s: None,
        branch_id_pos_e: None,
        bban_structure: &[
            N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N,
        ],
    },
    IbanFields {
        ctry_cd: [81, 65], // "QA" 29 characters
        bank_id_pos_s: Some(1),
        bank_id_pos_e: Some(4),
        branch_id_pos_s: None,
        branch_id_pos_e: None,
        bban_structure: &[
            A, A, A, A, C, C, C, C, C, C, C, C, C, C, C, C, C, C, C, C, C, C, C, C, C,
        ],
    },
    IbanFields {
        ctry_cd: [82, 79], // "RO" 24 characters
        bank_id_pos_s: Some(1),
        bank_id_pos_e: Some(4),
        branch_id_pos_s: None,
        branch_id_pos_e: None,
        bban_structure: &[A, A, A, A, C, C, C, C, C, C, C, C, C, C, C, C, C, C, C, C],
    },
    IbanFields {
        ctry_cd: [82, 83], // "RS" 22 characters
        bank_id_pos_s: Some(1),
        bank_id_pos_e: Some(3),
        branch_id_pos_s: None,
        branch_id_pos_e: None,
        bban_structure: &[N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N],
    },
    IbanFields {
        ctry_cd: [82, 85], // "RU" 33 characters
        bank_id_pos_s: Some(1),
        bank_id_pos_e: Some(9),
        branch_id_pos_s: Some(10),
        branch_id_pos_e: Some(14),
        bban_structure: &[
            N, N, N, N, N, N, N, N, N, N, N, N, N, N, C, C, C, C, C, C, C, C, C, C, C, C, C, C, C,
        ],
    },
    IbanFields {
        ctry_cd: [83, 65], // "SA" 24 characters
        bank_id_pos_s: Some(1),
        bank_id_pos_e: Some(2),
        branch_id_pos_s: None,
        branch_id_pos_e: None,
        bban_structure: &[N, N, C, C, C, C, C, C, C, C, C, C, C, C, C, C, C, C, C, C],
    },
    IbanFields {
        ctry_cd: [83, 67], // "SC" 31 characters
        bank_id_pos_s: Some(1),
        bank_id_pos_e: Some(6),
        branch_id_pos_s: Some(7),
        branch_id_pos_e: Some(8),
        bban_structure: &[
            A, A, A, A, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, A, A, A,
        ],
    },
    IbanFields {
        ctry_cd: [83, 68], // "SD" 18 characters
        bank_id_pos_s: Some(1),
        bank_id_pos_e: Some(2),
        branch_id_pos_s: None,
        branch_id_pos_e: None,
        bban_structure: &[N, N, N, N, N, N, N, N, N, N, N, N, N, N],
    },
    IbanFields {
        ctry_cd: [83, 69], // "SE" 24 characters
        bank_id_pos_s: Some(1),
        bank_id_pos_e: Some(3),
        branch_id_pos_s: None,
        branch_id_pos_e: None,
        bban_structure: &[N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N],
    },
    IbanFields {
        ctry_cd: [83, 73], // "SI" 19 characters
        bank_id_pos_s: Some(1),
        bank_id_pos_e: Some(5),
        branch_id_pos_s: None,
        branch_id_pos_e: None,
        bban_structure: &[N, N, N, N, N, N, N, N, N, N, N, N, N, N, N],
    },
    IbanFields {
        ctry_cd: [83, 75], // "SK" 24 characters
        bank_id_pos_s: Some(1),
        bank_id_pos_e: Some(4),
        branch_id_pos_s: None,
        branch_id_pos_e: None,
        bban_structure: &[N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N],
    },
    IbanFields {
        ctry_cd: [83, 77], // "SM" 27 characters
        bank_id_pos_s: Some(2),
        bank_id_pos_e: Some(6),
        branch_id_pos_s: Some(7),
        branch_id_pos_e: Some(11),
        bban_structure: &[
            A, N, N, N, N, N, N, N, N, N, N, C, C, C, C, C, C, C, C, C, C, C, C,
        ],
    },
    IbanFields {
        ctry_cd: [83, 79], // "SO" 23 characters
        bank_id_pos_s: Some(1),
        bank_id_pos_e: Some(4),
        branch_id_pos_s: Some(5),
        branch_id_pos_e: Some(7),
        bban_structure: &[N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N],
    },
    IbanFields {
        ctry_cd: [83, 84], // "ST" 25 characters
        bank_id_pos_s: Some(1),
        bank_id_pos_e: Some(4),
        branch_id_pos_s: Some(5),
        branch_id_pos_e: Some(8),
        bban_structure: &[
            N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N,
        ],
    },
    IbanFields {
        ctry_cd: [83, 86], // "SV" 28 characters
        bank_id_pos_s: Some(1),
        bank_id_pos_e: Some(4),
        branch_id_pos_s: None,
        branch_id_pos_e: None,
        bban_structure: &[
            A, A, A, A, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N,
        ],
    },
    IbanFields {
        ctry_cd: [84, 76], // "TL" 23 characters
        bank_id_pos_s: Some(1),
        bank_id_pos_e: Some(3),
        branch_id_pos_s: None,
        branch_id_pos_e: None,
        bban_structure: &[N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N],
    },
    IbanFields {
        ctry_cd: [84, 78], // "TN" 24 characters
        bank_id_pos_s: Some(1),
        bank_id_pos_e: Some(2),
        branch_id_pos_s: Some(3),
        branch_id_pos_e: Some(5),
        bban_structure: &[N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N],
    },
    IbanFields {
        ctry_cd: [84, 82], // "TR" 26 characters
        bank_id_pos_s: Some(1),
        bank_id_pos_e: Some(5),
        branch_id_pos_s: None,
        branch_id_pos_e: None,
        bban_structure: &[
            N, N, N, N, N, N, C, C, C, C, C, C, C, C, C, C, C, C, C, C, C, C,
        ],
    },
    IbanFields {
        ctry_cd: [85, 65], // "UA" 29 characters
        bank_id_pos_s: Some(1),
        bank_id_pos_e: Some(6),
        branch_id_pos_s: None,
        branch_id_pos_e: None,
        bban_structure: &[
            N, N, N, N, N, N, C, C, C, C, C, C, C, C, C, C, C, C, C, C, C, C, C, C, C,
        ],
    },
    IbanFields {
        ctry_cd: [86, 65], // "VA" 22 characters
        bank_id_pos_s: Some(1),
        bank_id_pos_e: Some(3),
        branch_id_pos_s: None,
        branch_id_pos_e: None,
        bban_structure: &[N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N],
    },
    IbanFields {
        ctry_cd: [86, 71], // "VG" 24 characters
        bank_id_pos_s: Some(1),
        bank_id_pos_e: Some(4),
        branch_id_pos_s: None,
        branch_id_pos_e: None,
        bban_structure: &[A, A, A, A, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N],
    },
    IbanFields {
        ctry_cd: [88, 75], // "XK" 20 characters
        bank_id_pos_s: Some(1),
        bank_id_pos_e: Some(2),
        branch_id_pos_s: Some(3),
        branch_id_pos_e: Some(4),
        bban_structure: &[N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N],
    },
    IbanFields {
        ctry_cd: [89, 69], // "YE" 30 characters
        bank_id_pos_s: Some(1),
        bank_id_pos_e: Some(4),
        branch_id_pos_s: Some(5),
        branch_id_pos_e: Some(8),
        bban_structure: &[
            A, A, A, A, N, N, N, N, C, C, C, C, C, C, C, C, C, C, C, C, C, C, C, C, C, C,
        ],
    },
];

// Compile-time check: each structure has the length given by the registry.
const _: () = {
    assert!(IBAN_DEFINITIONS[0].bban_structure.len() + 4 == 24); // AD
    assert!(IBAN_DEFINITIONS[1].bban_structure.len() + 4 == 23); // AE
    assert!(IBAN_DEFINITIONS[2].bban_structure.len() + 4 == 28); // AL
    assert!(IBAN_DEFINITIONS[3].bban_structure.len() + 4 == 20); // AT
    assert!(IBAN_DEFINITIONS[4].bban_structure.len() + 4 == 28); // AZ
    assert!(IBAN_DEFINITIONS[5].bban_structure.len() + 4 == 20); // BA
    assert!(IBAN_DEFINITIONS[6].bban_structure.len() + 4 == 16); // BE
    assert!(IBAN_DEFINITIONS[7].bban_structure.len() + 4 == 22); // BG
    assert!(IBAN_DEFINITIONS[8].bban_structure.len() + 4 == 22); // BH
    assert!(IBAN_DEFINITIONS[9].bban_structure.len() + 4 == 27); // BI
    assert!(IBAN_DEFINITIONS[10].bban_structure.len() + 4 == 29); // BR
    assert!(IBAN_DEFINITIONS[11].bban_structure.len() + 4 == 28); // BY
    assert!(IBAN_DEFINITIONS[12].bban_structure.len() + 4 == 21); // CH
    assert!(IBAN_DEFINITIONS[13].bban_structure.len() + 4 == 22); // CR
    assert!(IBAN_DEFINITIONS[14].bban_structure.len() + 4 == 28); // CY
    assert!(IBAN_DEFINITIONS[15].bban_structure.len() + 4 == 24); // CZ
    assert!(IBAN_DEFINITIONS[16].bban_structure.len() + 4 == 22); // DE
    assert!(IBAN_DEFINITIONS[17].bban_structure.len() + 4 == 27); // DJ
    assert!(IBAN_DEFINITIONS[18].bban_structure.len() + 4 == 18); // DK
    assert!(IBAN_DEFINITIONS[19].bban_structure.len() + 4 == 28); // DO
    assert!(IBAN_DEFINITIONS[20].bban_structure.len() + 4 == 20); // EE
    assert!(IBAN_DEFINITIONS[21].bban_structure.len() + 4 == 29); // EG
    assert!(IBAN_DEFINITIONS[22].bban_structure.len() + 4 == 24); // ES
    assert!(IBAN_DEFINITIONS[23].bban_structure.len() + 4 == 18); // FI
    assert!(IBAN_DEFINITIONS[24].bban_structure.len() + 4 == 18); // AX
    assert!(IBAN_DEFINITIONS[25].bban_structure.len() + 4 == 18); // FK
    assert!(IBAN_DEFINITIONS[26].bban_structure.len() + 4 == 18); // FO
    assert!(IBAN_DEFINITIONS[27].bban_structure.len() + 4 == 27); // FR
    assert!(IBAN_DEFINITIONS[28].bban_structure.len() + 4 == 27); // GF
    assert!(IBAN_DEFINITIONS[29].bban_structure.len() + 4 == 27); // GP
    assert!(IBAN_DEFINITIONS[30].bban_structure.len() + 4 == 27); // MQ
    assert!(IBAN_DEFINITIONS[31].bban_structure.len() + 4 == 27); // RE
    assert!(IBAN_DEFINITIONS[32].bban_structure.len() + 4 == 27); // PF
    assert!(IBAN_DEFINITIONS[33].bban_structure.len() + 4 == 27); // TF
    assert!(IBAN_DEFINITIONS[34].bban_structure.len() + 4 == 27); // YT
    assert!(IBAN_DEFINITIONS[35].bban_structure.len() + 4 == 27); // NC
    assert!(IBAN_DEFINITIONS[36].bban_structure.len() + 4 == 27); // BL
    assert!(IBAN_DEFINITIONS[37].bban_structure.len() + 4 == 27); // MF
    assert!(IBAN_DEFINITIONS[38].bban_structure.len() + 4 == 27); // PM
    assert!(IBAN_DEFINITIONS[39].bban_structure.len() + 4 == 27); // WF
    assert!(IBAN_DEFINITIONS[40].bban_structure.len() + 4 == 22); // GB
    assert!(IBAN_DEFINITIONS[41].bban_structure.len() + 4 == 22); // IM
    assert!(IBAN_DEFINITIONS[42].bban_structure.len() + 4 == 22); // JE
    assert!(IBAN_DEFINITIONS[43].bban_structure.len() + 4 == 22); // GG
    assert!(IBAN_DEFINITIONS[44].bban_structure.len() + 4 == 22); // GE
    assert!(IBAN_DEFINITIONS[45].bban_structure.len() + 4 == 23); // GI
    assert!(IBAN_DEFINITIONS[46].bban_structure.len() + 4 == 18); // GL
    assert!(IBAN_DEFINITIONS[47].bban_structure.len() + 4 == 27); // GR
    assert!(IBAN_DEFINITIONS[48].bban_structure.len() + 4 == 28); // GT
    assert!(IBAN_DEFINITIONS[49].bban_structure.len() + 4 == 28); // HN
    assert!(IBAN_DEFINITIONS[50].bban_structure.len() + 4 == 21); // HR
    assert!(IBAN_DEFINITIONS[51].bban_structure.len() + 4 == 28); // HU
    assert!(IBAN_DEFINITIONS[52].bban_structure.len() + 4 == 22); // IE
    assert!(IBAN_DEFINITIONS[53].bban_structure.len() + 4 == 23); // IL
    assert!(IBAN_DEFINITIONS[54].bban_structure.len() + 4 == 23); // IQ
    assert!(IBAN_DEFINITIONS[55].bban_structure.len() + 4 == 26); // IS
    assert!(IBAN_DEFINITIONS[56].bban_structure.len() + 4 == 27); // IT
    assert!(IBAN_DEFINITIONS[57].bban_structure.len() + 4 == 30); // JO
    assert!(IBAN_DEFINITIONS[58].bban_structure.len() + 4 == 30); // KW
    assert!(IBAN_DEFINITIONS[59].bban_structure.len() + 4 == 20); // KZ
    assert!(IBAN_DEFINITIONS[60].bban_structure.len() + 4 == 28); // LB
    assert!(IBAN_DEFINITIONS[61].bban_structure.len() + 4 == 32); // LC
    assert!(IBAN_DEFINITIONS[62].bban_structure.len() + 4 == 21); // LI
    assert!(IBAN_DEFINITIONS[63].bban_structure.len() + 4 == 20); // LT
    assert!(IBAN_DEFINITIONS[64].bban_structure.len() + 4 == 20); // LU
    assert!(IBAN_DEFINITIONS[65].bban_structure.len() + 4 == 21); // LV
    assert!(IBAN_DEFINITIONS[66].bban_structure.len() + 4 == 25); // LY
    assert!(IBAN_DEFINITIONS[67].bban_structure.len() + 4 == 27); // MC
    assert!(IBAN_DEFINITIONS[68].bban_structure.len() + 4 == 24); // MD
    assert!(IBAN_DEFINITIONS[69].bban_structure.len() + 4 == 22); // ME
    assert!(IBAN_DEFINITIONS[70].bban_structure.len() + 4 == 19); // MK
    assert!(IBAN_DEFINITIONS[71].bban_structure.len() + 4 == 20); // MN
    assert!(IBAN_DEFINITIONS[72].bban_structure.len() + 4 == 27); // MR
    assert!(IBAN_DEFINITIONS[73].bban_structure.len() + 4 == 31); // MT
    assert!(IBAN_DEFINITIONS[74].bban_structure.len() + 4 == 30); // MU
    assert!(IBAN_DEFINITIONS[75].bban_structure.len() + 4 == 28); // NI
    assert!(IBAN_DEFINITIONS[76].bban_structure.len() + 4 == 18); // NL
    assert!(IBAN_DEFINITIONS[77].bban_structure.len() + 4 == 15); // NO
    assert!(IBAN_DEFINITIONS[78].bban_structure.len() + 4 == 23); // OM
    assert!(IBAN_DEFINITIONS[79].bban_structure.len() + 4 == 24); // PK
    assert!(IBAN_DEFINITIONS[80].bban_structure.len() + 4 == 28); // PL
    assert!(IBAN_DEFINITIONS[81].bban_structure.len() + 4 == 29); // PS
    assert!(IBAN_DEFINITIONS[82].bban_structure.len() + 4 == 25); // PT
    assert!(IBAN_DEFINITIONS[83].bban_structure.len() + 4 == 29); // QA
    assert!(IBAN_DEFINITIONS[84].bban_structure.len() + 4 == 24); // RO
    assert!(IBAN_DEFINITIONS[85].bban_structure.len() + 4 == 22); // RS
    assert!(IBAN_DEFINITIONS[86].bban_structure.len() + 4 == 33); // RU
    assert!(IBAN_DEFINITIONS[87].bban_structure.len() + 4 == 24); // SA
    assert!(IBAN_DEFINITIONS[88].bban_structure.len() + 4 == 31); // SC
    assert!(IBAN_DEFINITIONS[89].bban_structure.len() + 4 == 18); // SD
    assert!(IBAN_DEFINITIONS[90].bban_structure.len() + 4 == 24); // SE
    assert!(IBAN_DEFINITIONS[91].bban_structure.len() + 4 == 19); // SI
    assert!(IBAN_DEFINITIONS[92].bban_structure.len() + 4 == 24); // SK
    assert!(IBAN_DEFINITIONS[93].bban_structure.len() + 4 == 27); // SM
    assert!(IBAN_DEFINITIONS[94].bban_structure.len() + 4 == 23); // SO
    assert!(IBAN_DEFINITIONS[95].bban_structure.len() + 4 == 25); // ST
    assert!(IBAN_DEFINITIONS[96].bban_structure.len() + 4 == 28); // SV
    assert!(IBAN_DEFINITIONS[97].bban_structure.len() + 4 == 23); // TL
    assert!(IBAN_DEFINITIONS[98].bban_structure.len() + 4 == 24); // TN
    assert!(IBAN_DEFINITIONS[99].bban_structure.len() + 4 == 26); // TR
    assert!(IBAN_DEFINITIONS[100].bban_structure.len() + 4 == 29); // UA
    assert!(IBAN_DEFINITIONS[101].bban_structure.len() + 4 == 22); // VA
    assert!(IBAN_DEFINITIONS[102].bban_structure.len() + 4 == 24); // VG
    assert!(IBAN_DEFINITIONS[103].bban_structure.len() + 4 == 20); // XK
    assert!(IBAN_DEFINITIONS[104].bban_structure.len() + 4 == 30); // YE
};

/// Two-letter codes of the opt-in, non-registry countries, in the same order as
/// `NON_REGISTRY_IBAN_DEFINITIONS`.
#[cfg(feature = "non_registry")]
pub const NON_REGISTRY_COUNTRIES: &[[u8; 2]] = &[
    *b"AO", *b"BF", *b"BJ", *b"CF", *b"CG", *b"CI", *b"CM", *b"CV", *b"DZ", *b"GA", *b"GQ", *b"GW",
    *b"IR", *b"KM", *b"MA", *b"MG", *b"ML", *b"MZ", *b"NE", *b"SN", *b"TD", *b"TG",
];

#[cfg(feature = "non_registry")]
pub static NON_REGISTRY_IBAN_DEFINITIONS: [IbanFields; 22] = [
    IbanFields {
        ctry_cd: [65, 79], // "AO" 25 characters
        bank_id_pos_s: Some(1),
        bank_id_pos_e: Some(4),
        branch_id_pos_s: Some(5),
        branch_id_pos_e: Some(8),
        bban_structure: &[
            N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N,
        ],
    },
    IbanFields {
        ctry_cd: [66, 70], // "BF" 28 characters
        bank_id_pos_s: Some(1),
        bank_id_pos_e: Some(5),
        branch_id_pos_s: Some(6),
        branch_id_pos_e: Some(10),
        bban_structure: &[
            C, C, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N,
        ],
    },
    IbanFields {
        ctry_cd: [66, 74], // "BJ" 28 characters
        bank_id_pos_s: Some(1),
        bank_id_pos_e: Some(5),
        branch_id_pos_s: Some(6),
        branch_id_pos_e: Some(10),
        bban_structure: &[
            C, C, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N,
        ],
    },
    IbanFields {
        ctry_cd: [67, 70], // "CF" 27 characters
        bank_id_pos_s: Some(1),
        bank_id_pos_e: Some(5),
        branch_id_pos_s: Some(6),
        branch_id_pos_e: Some(10),
        bban_structure: &[
            N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N,
        ],
    },
    IbanFields {
        ctry_cd: [67, 71], // "CG" 27 characters
        bank_id_pos_s: Some(1),
        bank_id_pos_e: Some(5),
        branch_id_pos_s: Some(6),
        branch_id_pos_e: Some(10),
        bban_structure: &[
            N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N,
        ],
    },
    IbanFields {
        ctry_cd: [67, 73], // "CI" 28 characters
        bank_id_pos_s: Some(1),
        bank_id_pos_e: Some(5),
        branch_id_pos_s: Some(6),
        branch_id_pos_e: Some(10),
        bban_structure: &[
            A, A, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N,
        ],
    },
    IbanFields {
        ctry_cd: [67, 77], // "CM" 27 characters
        bank_id_pos_s: Some(1),
        bank_id_pos_e: Some(5),
        branch_id_pos_s: Some(6),
        branch_id_pos_e: Some(10),
        bban_structure: &[
            N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N,
        ],
    },
    IbanFields {
        ctry_cd: [67, 86], // "CV" 25 characters
        bank_id_pos_s: Some(1),
        bank_id_pos_e: Some(4),
        branch_id_pos_s: Some(5),
        branch_id_pos_e: Some(8),
        bban_structure: &[
            N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N,
        ],
    },
    IbanFields {
        ctry_cd: [68, 90], // "DZ" 26 characters
        bank_id_pos_s: Some(1),
        bank_id_pos_e: Some(5),
        branch_id_pos_s: Some(6),
        branch_id_pos_e: Some(10),
        bban_structure: &[
            N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N,
        ],
    },
    IbanFields {
        ctry_cd: [71, 65], // "GA" 27 characters
        bank_id_pos_s: Some(1),
        bank_id_pos_e: Some(5),
        branch_id_pos_s: Some(6),
        branch_id_pos_e: Some(10),
        bban_structure: &[
            N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N,
        ],
    },
    IbanFields {
        ctry_cd: [71, 81], // "GQ" 27 characters
        bank_id_pos_s: Some(1),
        bank_id_pos_e: Some(5),
        branch_id_pos_s: Some(6),
        branch_id_pos_e: Some(10),
        bban_structure: &[
            N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N,
        ],
    },
    IbanFields {
        ctry_cd: [71, 87], // "GW" 25 characters
        bank_id_pos_s: None,
        bank_id_pos_e: None,
        branch_id_pos_s: None,
        branch_id_pos_e: None,
        bban_structure: &[
            C, C, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N,
        ],
    },
    IbanFields {
        ctry_cd: [73, 82], // "IR" 26 characters
        bank_id_pos_s: None,
        bank_id_pos_e: None,
        branch_id_pos_s: None,
        branch_id_pos_e: None,
        bban_structure: &[
            N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N,
        ],
    },
    IbanFields {
        ctry_cd: [75, 77], // "KM" 27 characters
        bank_id_pos_s: Some(1),
        bank_id_pos_e: Some(5),
        branch_id_pos_s: Some(6),
        branch_id_pos_e: Some(10),
        bban_structure: &[
            N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N,
        ],
    },
    IbanFields {
        ctry_cd: [77, 65], // "MA" 28 characters
        bank_id_pos_s: Some(1),
        bank_id_pos_e: Some(3),
        branch_id_pos_s: Some(4),
        branch_id_pos_e: Some(6),
        bban_structure: &[
            N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N,
        ],
    },
    IbanFields {
        ctry_cd: [77, 71], // "MG" 27 characters
        bank_id_pos_s: Some(1),
        bank_id_pos_e: Some(5),
        branch_id_pos_s: Some(6),
        branch_id_pos_e: Some(10),
        bban_structure: &[
            N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N,
        ],
    },
    IbanFields {
        ctry_cd: [77, 76], // "ML" 28 characters
        bank_id_pos_s: Some(1),
        bank_id_pos_e: Some(5),
        branch_id_pos_s: Some(6),
        branch_id_pos_e: Some(10),
        bban_structure: &[
            C, C, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N,
        ],
    },
    IbanFields {
        ctry_cd: [77, 90], // "MZ" 25 characters
        bank_id_pos_s: Some(1),
        bank_id_pos_e: Some(4),
        branch_id_pos_s: Some(5),
        branch_id_pos_e: Some(8),
        bban_structure: &[
            N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N,
        ],
    },
    IbanFields {
        ctry_cd: [78, 69], // "NE" 28 characters
        bank_id_pos_s: Some(1),
        bank_id_pos_e: Some(5),
        branch_id_pos_s: Some(6),
        branch_id_pos_e: Some(10),
        bban_structure: &[
            A, A, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N,
        ],
    },
    IbanFields {
        ctry_cd: [83, 78], // "SN" 28 characters
        bank_id_pos_s: Some(1),
        bank_id_pos_e: Some(5),
        branch_id_pos_s: Some(6),
        branch_id_pos_e: Some(10),
        bban_structure: &[
            A, A, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N,
        ],
    },
    IbanFields {
        ctry_cd: [84, 68], // "TD" 27 characters
        bank_id_pos_s: Some(1),
        bank_id_pos_e: Some(5),
        branch_id_pos_s: Some(6),
        branch_id_pos_e: Some(10),
        bban_structure: &[
            N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N,
        ],
    },
    IbanFields {
        ctry_cd: [84, 71], // "TG" 28 characters
        bank_id_pos_s: Some(1),
        bank_id_pos_e: Some(5),
        branch_id_pos_s: Some(6),
        branch_id_pos_e: Some(10),
        bban_structure: &[
            A, A, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N,
        ],
    },
];

#[cfg(not(feature = "non_registry"))]
pub static NON_REGISTRY_IBAN_DEFINITIONS: [IbanFields; 0] = [];

#[cfg(feature = "non_registry")]
const _: () = {
    assert!(NON_REGISTRY_IBAN_DEFINITIONS[0].bban_structure.len() + 4 == 25); // AO
    assert!(NON_REGISTRY_IBAN_DEFINITIONS[1].bban_structure.len() + 4 == 28); // BF
    assert!(NON_REGISTRY_IBAN_DEFINITIONS[2].bban_structure.len() + 4 == 28); // BJ
    assert!(NON_REGISTRY_IBAN_DEFINITIONS[3].bban_structure.len() + 4 == 27); // CF
    assert!(NON_REGISTRY_IBAN_DEFINITIONS[4].bban_structure.len() + 4 == 27); // CG
    assert!(NON_REGISTRY_IBAN_DEFINITIONS[5].bban_structure.len() + 4 == 28); // CI
    assert!(NON_REGISTRY_IBAN_DEFINITIONS[6].bban_structure.len() + 4 == 27); // CM
    assert!(NON_REGISTRY_IBAN_DEFINITIONS[7].bban_structure.len() + 4 == 25); // CV
    assert!(NON_REGISTRY_IBAN_DEFINITIONS[8].bban_structure.len() + 4 == 26); // DZ
    assert!(NON_REGISTRY_IBAN_DEFINITIONS[9].bban_structure.len() + 4 == 27); // GA
    assert!(NON_REGISTRY_IBAN_DEFINITIONS[10].bban_structure.len() + 4 == 27); // GQ
    assert!(NON_REGISTRY_IBAN_DEFINITIONS[11].bban_structure.len() + 4 == 25); // GW
    assert!(NON_REGISTRY_IBAN_DEFINITIONS[12].bban_structure.len() + 4 == 26); // IR
    assert!(NON_REGISTRY_IBAN_DEFINITIONS[13].bban_structure.len() + 4 == 27); // KM
    assert!(NON_REGISTRY_IBAN_DEFINITIONS[14].bban_structure.len() + 4 == 28); // MA
    assert!(NON_REGISTRY_IBAN_DEFINITIONS[15].bban_structure.len() + 4 == 27); // MG
    assert!(NON_REGISTRY_IBAN_DEFINITIONS[16].bban_structure.len() + 4 == 28); // ML
    assert!(NON_REGISTRY_IBAN_DEFINITIONS[17].bban_structure.len() + 4 == 25); // MZ
    assert!(NON_REGISTRY_IBAN_DEFINITIONS[18].bban_structure.len() + 4 == 28); // NE
    assert!(NON_REGISTRY_IBAN_DEFINITIONS[19].bban_structure.len() + 4 == 28); // SN
    assert!(NON_REGISTRY_IBAN_DEFINITIONS[20].bban_structure.len() + 4 == 27); // TD
    assert!(NON_REGISTRY_IBAN_DEFINITIONS[21].bban_structure.len() + 4 == 28); // TG
};
