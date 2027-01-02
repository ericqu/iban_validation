// Reads one IBAN per line, prints one JSON list per IBAN: [accepted, bank, branch] for each crate.
use iban_validate::IbanLike as _;
use std::{io::Read, panic::catch_unwind, str::FromStr};

fn ids(bank: Option<&str>, branch: Option<&str>) -> String {
    format!("[true,\"{}\",\"{}\"]", bank.unwrap_or(""), branch.unwrap_or(""))
}

fn guard(f: impl FnOnce() -> String + std::panic::UnwindSafe) -> String {
    catch_unwind(f).unwrap_or_else(|_| "[\"crash\",null,null]".into())
}

fn main() {
    std::panic::set_hook(Box::new(|_| {}));
    let mut input = String::new();
    std::io::stdin().read_to_string(&mut input).unwrap();
    for s in input.split('\n') {
        let a = guard(|| format!("[{},null,null]", iban_check::validate(s).is_ok()));
        let b = guard(|| match iban_validate::Iban::from_str(s) {
            Ok(i) => ids(i.bank_identifier(), i.branch_identifier()),
            Err(_) => "[false,\"\",\"\"]".into(),
        });
        let c = guard(|| match iban_short::Iban::from_str(s) {
            Ok(i) => { let i = i.bban(); ids(i.bank_identifier(), i.branch_identifier()) }
            Err(_) => "[false,\"\",\"\"]".into(),
        });
        println!("[{a},{b},{c}]");
    }
}
