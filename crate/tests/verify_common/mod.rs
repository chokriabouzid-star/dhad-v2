#![allow(dead_code)]
//! أدوات قراءة ملفات verify/ دون تعديلها.

use std::env;
use std::fs;
use std::path::PathBuf;

use dhad_v2::Atom;

pub fn verify_dir() -> PathBuf {
    PathBuf::from(env::var("DHAD_VERIFY_DIR").expect("DHAD_VERIFY_DIR must be set"))
}

pub fn read_verify(name: &str) -> String {
    fs::read_to_string(verify_dir().join(name)).unwrap_or_else(|e| panic!("read {name}: {e}"))
}

pub fn decode_hex(s: &str) -> Vec<u8> {
    let s = s.trim();
    assert!(s.len().is_multiple_of(2), "odd hex length");
    let (pairs, rem) = s.as_bytes().as_chunks::<2>();
    assert!(rem.is_empty(), "odd hex length");
    pairs
        .iter()
        .map(|c| {
            let hi = (c[0] as char).to_digit(16).expect("hex digit");
            let lo = (c[1] as char).to_digit(16).expect("hex digit");
            ((hi << 4) | lo) as u8
        })
        .collect()
}

/// سجلات الذرّات: 8 بايت LE لكل ذرّة، hex متتابع.
pub fn parse_atoms_hex(s: &str) -> Vec<Atom> {
    let bytes = decode_hex(s);
    assert!(
        bytes.len().is_multiple_of(Atom::SIZE),
        "partial atom record"
    );
    let (records, rem) = bytes.as_chunks::<{ Atom::SIZE }>();
    assert!(rem.is_empty(), "partial atom record");
    records.iter().map(|c| Atom::from_bytes(*c)).collect()
}
