//! حالات C1/C2/C3 المشتقة يدويًّا: `verify/k1b-order-cases.tsv` (16 حالة).

use std::env;
use std::fs;
use std::path::PathBuf;

use dhad_v2::{Atom, validate_atom};

fn hex_u16(s: &str) -> u16 {
    u16::from_str_radix(s.trim(), 16).expect("u16 hex")
}
fn hex_u8(s: &str) -> u8 {
    u8::from_str_radix(s.trim(), 16).expect("u8 hex")
}

#[test]
fn order_cases_match_expected_first_error() {
    let dir = PathBuf::from(env::var("DHAD_VERIFY_DIR").expect("DHAD_VERIFY_DIR must be set"));
    let text = fs::read_to_string(dir.join("k1b-order-cases.tsv")).expect("read order cases");
    let mut count = 0usize;
    for line in text
        .lines()
        .filter(|l| !l.trim().is_empty() && !l.starts_with('#'))
    {
        let f: Vec<&str> = line.split('\t').collect();
        assert_eq!(f.len(), 7, "bad row: {line}");
        let id = f[0];
        let atom = Atom {
            base: hex_u16(f[1]),
            marks: hex_u16(f[2]),
            flags: hex_u8(f[3]),
            prosody: 0,
            reserved: hex_u16(f[4]),
        };
        let expected = f[5];
        let got = match validate_atom(&atom) {
            Ok(()) => "OK",
            Err(e) => e.name(),
        };
        assert_eq!(got, expected, "{id}: {atom:?}");
        count += 1;
    }
    assert_eq!(count, 16, "expected 16 order cases");
    println!("ORDER_CASES {count}/16");
}
