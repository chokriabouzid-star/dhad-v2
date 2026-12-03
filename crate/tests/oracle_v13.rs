//! اختبار تفاضلي مستقل: نواة V2 مقابل v1.3 (`dhad::invariants::validate_atom`).
//!
//! فضاء المرحلة 0/1: prosody = 0. فضاء K1-ب: prosody ∈ 0..=255.
//! الدلتات المعلنة مستبعدة من الفضاء نفسه: base 0x0023 والصغائر، والعلم 0x08.

use std::collections::BTreeMap;

use dhad::model::{DhadAtom, ErrorKind};
use dhad_v2::{Atom, validate_atom};

fn bases() -> impl Iterator<Item = u16> {
    (0u16..=0x0120)
        .chain([0x01FF, 0x8000, 0xFFFF])
        .filter(|b| !matches!(b, 0x0023 | 0x010A..=0x010E))
}

fn marks() -> impl Iterator<Item = u16> {
    (0u16..=0x3F).chain([0x8000, 0xFFFF])
}

fn flags() -> impl Iterator<Item = u8> {
    (0u8..=0x0F).filter(|f| *f != 0x08)
}

fn v13_error_name(e: &ErrorKind) -> &'static str {
    match e {
        ErrorKind::InputTooLarge(_) => "InputTooLarge",
        ErrorKind::MalformedUtf8 { .. } => "MalformedUtf8",
        ErrorKind::UnmappedCodepoint { .. } => "UnmappedCodepoint",
        ErrorKind::OrphanDiacritic { .. } => "OrphanDiacritic",
        ErrorKind::InvalidMarkCombo { .. } => "InvalidMarkCombo",
        ErrorKind::InvalidFlagCombo { .. } => "InvalidFlagCombo",
        ErrorKind::InvalidProsody { .. } => "InvalidProsody",
        ErrorKind::ReservedFieldNonZero { .. } => "ReservedFieldNonZero",
    }
}

fn run_space(full_prosody: bool) {
    let all_prosodies: Vec<u8> = (0..=255).collect();
    let zero_prosody = [0u8];
    let prosodies: &[u8] = if full_prosody {
        &all_prosodies
    } else {
        &zero_prosody
    };
    let mut total = 0u64;
    let mut diffs = 0u64;
    let mut categories: BTreeMap<(&'static str, &'static str), u64> = BTreeMap::new();
    let mut examples: BTreeMap<(&'static str, &'static str), Vec<String>> = BTreeMap::new();

    for base in bases() {
        for marks in marks() {
            for flags in flags() {
                for reserved in [0u16, 1] {
                    for &prosody in prosodies {
                        total += 1;
                        let v13_atom = DhadAtom {
                            base,
                            marks,
                            flags,
                            prosody,
                            reserved,
                        };
                        let v2_atom = Atom {
                            base,
                            marks,
                            flags,
                            prosody,
                            reserved,
                        };
                        let v13 = dhad::invariants::validate_atom(&v13_atom, 0)
                            .err()
                            .map(|e| v13_error_name(&e));
                        let v2 = validate_atom(&v2_atom).err().map(|e| e.name());
                        if v13 != v2 {
                            diffs += 1;
                            let key = (v13.unwrap_or("Ok"), v2.unwrap_or("Ok"));
                            *categories.entry(key).or_default() += 1;
                            let slot = examples.entry(key).or_default();
                            if slot.len() < 5 {
                                slot.push(format!(
                                    "base={base:#06X} marks={marks:#06X} flags={flags:#04X} prosody={prosody:#04X} reserved={reserved:#06X}"
                                ));
                            }
                        }
                    }
                }
            }
        }
    }

    println!(
        "ORACLE mode={} total={total} diffs={diffs}",
        if full_prosody {
            "prosody-0..255"
        } else {
            "prosody-0"
        }
    );
    for (key, count) in &categories {
        println!("DIFF v1.3={} v2={} count={count}", key.0, key.1);
        if let Some(ex) = examples.get(key) {
            for e in ex {
                println!("  {e}");
            }
        }
    }

    if full_prosody {
        assert_eq!(total, 144_967_680, "full-space size");
        assert_eq!(diffs, 0, "K1-b oracle must have zero differences");
    } else {
        // بوابة 1: النواة بعد C1–C3 يجب أن تساوي v1.3 تمامًا على فضاء 0.5.
        // أرقام الأساس قبل التصحيح (46,318 اختلافًا في 3 فئات) محفوظة في
        // out/logs/s0_oracle-v13-stage0-baseline.log.
        assert_eq!(total, 566_280, "stage-0/1 space size");
        assert_eq!(diffs, 0, "K1-a' oracle must have zero differences");
        assert!(categories.is_empty(), "no difference categories expected");
    }
}

#[test]
fn oracle_v13_stage0_space() {
    run_space(false);
}

#[test]
#[ignore = "144,967,680 atoms; run explicitly in --release for K1-b gate 2"]
fn oracle_v13_full_prosody_space() {
    run_space(true);
}
