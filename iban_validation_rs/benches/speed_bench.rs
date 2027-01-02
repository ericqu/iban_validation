use criterion::{Criterion, Throughput, black_box, criterion_group, criterion_main};
use iban_validation_rs::{
    CountrySet, Iban, OwnedIban, Separators, validate_iban_get_numeric, validate_iban_str,
    validate_iban_str_print, validate_iban_str_print_with_separators,
};

pub fn bench_validate_iban_str(c: &mut Criterion) {
    c.bench_function("bench_validate_iban_str", |b| {
        b.iter(|| validate_iban_str(black_box("DE44500105175407324931")))
    });
}

pub fn bench_validate_print_iban_str(c: &mut Criterion) {
    c.bench_function("validate_iban_str_print", |b| {
        b.iter(|| validate_iban_str_print(black_box("DE44 5001 0517 5407 3249 31")))
    });
}

pub fn bench_validate_iban_num(c: &mut Criterion) {
    c.bench_function("bench_validate_iban_num", |b| {
        b.iter(|| validate_iban_get_numeric(black_box("DE44500105175407324931")))
    });
}

pub fn bench_validate_iban_str_long(c: &mut Criterion) {
    let tc = vec![
        "AD1200012030200359100100",
        "AE070331234567890123456",
        "AL47212110090000000235698741",
        "AT611904300234573201",
        "AZ21NABZ00000000137010001944",
        "BA391290079401028494",
        "BE68539007547034",
        "BG80BNBG96611020345678",
        "BH67BMAG00001299123456",
        "BI4210000100010000332045181",
        "BR1800360305000010009795493C1",
        "BY13NBRB3600900000002Z00AB00",
        "CH9300762011623852957",
        "CR05015202001026284066",
        "CY17002001280000001200527600",
        "CZ6508000000192000145399",
        "DE89370400440532013000",
        "DJ2100010000000154000100186",
        "DK5000400440116243",
        "DO28BAGR00000001212453611324",
        "EE382200221020145685",
        "EG380019000500000000263180002",
        "ES9121000418450200051332",
        "FI2112345600000785",
        "FK88SC123456789012",
        "FO6264600001631634",
        "FR1420041010050500013M02606",
        "GB29NWBK60161331926819",
        "GE29NB0000000101904917",
        "GI75NWBK000000007099453",
        "GL8964710001000206",
        "GR1601101250000000012300695",
        "GT82TRAJ01020000001210029690",
        "HR1210010051863000160",
        "HU42117730161111101800000000",
        "IE29AIBK93115212345678",
        "IL620108000000099999999",
        "IQ98NBIQ850123456789012",
        "IS140159260076545510730339",
        "IT60X0542811101000000123456",
        "JO94CBJO0010000000000131000302",
        "KW81CBKU0000000000001234560101",
        "KZ86125KZT5004100100",
        "LB62099900000001001901229114",
        "LC55HEMM000100010012001200023015",
        "LI21088100002324013AA",
        "LT121000011101001000",
        "LU280019400644750000",
        "LV80BANK0000435195001",
        "LY83002048000020100120361",
        "MC5811222000010123456789030",
        "MD24AG000225100013104168",
        "ME25505000012345678951",
        "MK07250120000058984",
        "MN121234123456789123",
        "MR1300020001010000123456753",
        "MT84MALT011000012345MTLCAST001S",
        "MU17BOMM0101101030300200000MUR",
        "NL91ABNA0417164300",
        "NO9386011117947",
        "OM810180000001299123456",
        "PL61109010140000071219812874",
        "PS92PALS000000000400123456702",
        "PT50000201231234567890154",
        "QA58DOHB00001234567890ABCDEFG",
        "RO49AAAA1B31007593840000",
        "RS35260005601001611379",
        "SA0380000000608010167519",
        "SC18SSCB11010000000000001497USD",
        "SD2129010501234001",
        "SE4550000000058398257466",
        "SI56263300012039086",
        "SK3112000000198742637541",
        "SM86U0322509800000000270100",
        "SO211000001001000100141",
        "SV62CENR00000000000000700025",
        "TL380080012345678910157",
        "TN5910006035183598478831",
        "TR330006100519786457841326",
        "UA213223130000026007233566001",
        "VA59001123000012345678",
        "VG96VPVG0000012345678901",
        "XK051212012345678906",
        "YE15CBYE0001018861234567891234",
        "GB82WEST12345698765432",
        "IT60X0542811101000000123456",
        "JO94CBJO0010000000000131000302",
        "KW81CBKU0000000000001234560101",
        "KZ86125KZT5004100100",
        "LB62099900000001001901229114",
        "LC55HEMM000100010012001200023015",
        "LI21088100002324013AA",
        "LT121000011101001000",
        "LU280019400644750000",
        "LV80BANK0000435195001",
        "LY83002048000020100120361",
        "DE89370400440532013000",
        "DE89370400440532013000",
        "DE89370400440532013000",
        "DE89370400440532013000",
        "DE89370400440532013000",
    ];

    c.bench_function("bench_validate_iban_str_long", |b| {
        b.iter(|| {
            for iban in &tc {
                let _ = validate_iban_str(black_box(iban));
            }
        })
    });
}

pub fn iban_validation_new_struct(c: &mut Criterion) {
    c.bench_function("iban_validation_new_struct", |b| {
        b.iter(|| iban_validation_rs::Iban::new(black_box("DE44500105175407324931")))
    });
}

/// The owned type, and the print format with dashes: to compare with the benches above.
pub fn owned_and_dashes(c: &mut Criterion) {
    const DASHES: &str = "DE44-5001-0517-5407-3249-31";
    let dashes = Separators::SpacesAndDashes;
    let owned = OwnedIban::new("DE44500105175407324931").unwrap();
    c.bench_function("owned_iban_new", |b| {
        b.iter(|| OwnedIban::new(black_box("DE44500105175407324931")))
    });
    c.bench_function("iban_to_owned_string", |b| {
        b.iter(|| Iban::new(black_box("DE44500105175407324931")).map(|i| i.get_iban().to_owned()))
    });
    c.bench_function("owned_iban_from_print", |b| {
        b.iter(|| OwnedIban::from_print(black_box("DE44 5001 0517 5407 3249 31")))
    });
    c.bench_function("owned_iban_from_print_dashes", |b| {
        b.iter(|| {
            OwnedIban::from_print_with_separators(black_box(DASHES), CountrySet::Registry, dashes)
        })
    });
    c.bench_function("validate_iban_str_print_dashes", |b| {
        b.iter(|| {
            validate_iban_str_print_with_separators(black_box(DASHES), CountrySet::Registry, dashes)
        })
    });
    c.bench_function("owned_iban_as_str", |b| {
        b.iter(|| black_box(&owned).as_str().len())
    });
    c.bench_function("owned_iban_as_iban", |b| {
        b.iter(|| black_box(&owned).as_iban().bank_id().is_some())
    });
}

/// Columns rather than one IBAN: the example of every country, then the same damaged in one
/// way. Letters where a country accepts both digits and letters take a slower path.
pub fn columns(c: &mut Criterion) {
    let examples: Vec<&str> = include_str!("../data/IBAN Examples.txt")
        .lines()
        .filter(|line| validate_iban_str(line).is_ok())
        .collect();
    let change = |position: usize, character: fn(&str) -> &'static str| -> Vec<String> {
        let replace = |iban: &&str| {
            let mut iban = iban.to_string();
            iban.replace_range(position..position + 1, character(&iban));
            iban
        };
        examples.iter().map(replace).collect()
    };
    let columns = [
        (
            "all_countries",
            examples.iter().map(|iban| iban.to_string()).collect(),
        ),
        (
            "letters_in_c_positions",
            [
                "BR1800360305000010009795493C1",
                "FR1420041010050500013M02606",
                "IT67X0542811101000000ABC456",
                "MT84MALT011000012345MTLCAST001S",
                "MU17BOMM0101101030300200000MUR",
                "QA58DOHB00001234567890ABCDEFG",
                "RO49AAAA1B31007593840000",
            ]
            .map(|iban| {
                assert!(validate_iban_str(iban).is_ok(), "{iban}");
                iban.to_string()
            })
            .to_vec(),
        ),
        (
            "wrong_check_digits",
            change(3, |iban| if &iban[3..4] == "5" { "6" } else { "5" }),
        ),
        ("wrong_character", change(12, |_| "?")),
    ];
    let mut group = c.benchmark_group("columns");
    for (name, ibans) in &columns {
        group.throughput(Throughput::Elements(ibans.len() as u64));
        group.bench_function(*name, |b| {
            b.iter(|| {
                for iban in ibans {
                    let _ = black_box(validate_iban_str(black_box(iban)));
                }
            })
        });
    }
    group.finish();
}

criterion_group!(
    benches,
    columns,
    bench_validate_iban_str,
    bench_validate_iban_num,
    bench_validate_iban_str_long,
    iban_validation_new_struct,
    bench_validate_print_iban_str,
    owned_and_dashes
);
criterion_main!(benches);
