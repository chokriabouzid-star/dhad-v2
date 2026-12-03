//! المراسي الأربعة (+الفارغ) — القيمة الكاملة 32 بايت من base-characters.dhad-core-v2.json.
mod common;
use common::{data_lines, parse_atoms};
use dhad_v2::hash::{core_hash_v2, to_hex};

const ANCHORS: &str = include_str!("data/k1a_anchors.txt");

#[test]
fn four_anchors_pass() {
    let rows = data_lines(ANCHORS);
    let mut pass = 0;
    for (name, expected, atoms_s) in &rows {
        let atoms = parse_atoms(atoms_s);
        let got = core_hash_v2(&atoms).unwrap_or_else(|e| panic!("{name}: rejected {e}"));
        assert_eq!(&to_hex(&got), expected, "anchor {name} mismatch");
        pass += 1;
    }
    assert_eq!(
        pass, 4,
        "expected exactly the four anchors (empty, alef, beh, beh_fatha)"
    );
}

#[test]
fn anchor_prefixes_match_brief() {
    // بادئات المراسي كما في البريف: dc9eb85b · 103ad822 · 0e3eca62 · 4e9469c4
    let rows = data_lines(ANCHORS);
    let prefixes = ["dc9eb85b", "103ad822", "0e3eca62", "4e9469c4"];
    for (i, (_, expected, _)) in rows.iter().enumerate() {
        assert!(expected.starts_with(prefixes[i]), "row {i} prefix");
    }
}
