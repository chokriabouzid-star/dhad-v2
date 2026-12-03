//! `verify/k1b-cases.json`: ‏26 حالة — CoreHash في K1-أ′، ثم الهاشان في K1-ب.

mod verify_common;

use dhad_v2::hash::{core_hash_v2, phonetic_hash_v2, to_hex};
use serde_json::Value;
use verify_common::{parse_atoms_hex, read_verify};

const EXPECTED_CASES: usize = 26;
const PHONETIC_ANCHORS: [(&str, &str); 5] = [
    (
        "anchor-empty",
        "e12e198a416865492cedaaf0e618e6c0313f6b4f608f374d6969c7fb5a4ace22",
    ),
    (
        "anchor-alef",
        "5970f0026a82af33b3691fa9519510952df93d0851b8fc38044a6d060daefa41",
    ),
    (
        "anchor-beh",
        "9fb7ea4b5f1e7f04526eb09f41d996cf1912cc4e127e3cbefc77e3f6c87fc5a5",
    ),
    (
        "anchor-beh-fatha",
        "5858f85558d4fd89f6bfd22d9c41d47ae1f90d5180e08cbc5230839edf0f5ad9",
    ),
    (
        "prosody-TF",
        "d3b211ace00214c8ee1ec58907fb2e41c5b85f34e0bb6429f348cf1cb36f0e77",
    ),
];

fn load_cases() -> Value {
    let v: Value = serde_json::from_str(&read_verify("k1b-cases.json")).expect("valid JSON");
    assert_eq!(
        v["cases"].as_array().expect("cases array").len(),
        EXPECTED_CASES
    );
    v
}

fn atoms_of(case: &Value) -> Vec<dhad_v2::Atom> {
    let atoms = parse_atoms_hex(case["atoms_hex"].as_str().expect("atoms_hex"));
    assert_eq!(
        atoms.len(),
        case["atom_count"].as_u64().expect("atom_count") as usize,
        "{}",
        case["name"]
    );
    atoms
}

#[test]
fn k1b_cases_core_hash_26_of_26() {
    let v = load_cases();
    for case in v["cases"].as_array().unwrap() {
        let name = case["name"].as_str().unwrap();
        let atoms = atoms_of(case);
        let got = core_hash_v2(&atoms).unwrap_or_else(|e| panic!("{name}: rejected {e}"));
        assert_eq!(
            to_hex(&got),
            case["core_hash_v2"].as_str().unwrap(),
            "{name} core"
        );
    }
    println!("K1B_CASES_CORE {EXPECTED_CASES}/{EXPECTED_CASES}");
}

#[test]
fn k1b_cases_phonetic_hash_26_of_26_and_five_anchors() {
    let v = load_cases();
    let cases = v["cases"].as_array().unwrap();
    for case in cases {
        let name = case["name"].as_str().unwrap();
        let atoms = atoms_of(case);
        let got = phonetic_hash_v2(&atoms).unwrap_or_else(|e| panic!("{name}: rejected {e}"));
        assert_eq!(
            to_hex(&got),
            case["phonetic_hash_v2"].as_str().unwrap(),
            "{name} phonetic"
        );
    }
    for (name, expected) in PHONETIC_ANCHORS {
        let case = cases
            .iter()
            .find(|c| c["name"].as_str() == Some(name))
            .unwrap_or_else(|| panic!("missing anchor {name}"));
        assert_eq!(
            case["phonetic_hash_v2"].as_str().unwrap(),
            expected,
            "anchor {name}"
        );
    }
    println!("K1B_CASES_PHONETIC {EXPECTED_CASES}/{EXPECTED_CASES}; ANCHORS 5/5");
}
