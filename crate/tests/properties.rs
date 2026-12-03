//! خواص فصل طبقات الهاش في K1-ب (البوابة 2 §5).

use dhad_v2::Atom;
use dhad_v2::hash::{core_hash_v2, phonetic_hash_v2};

fn both(atom: Atom) -> ([u8; 32], [u8; 32]) {
    (
        core_hash_v2(&[atom]).expect("core"),
        phonetic_hash_v2(&[atom]).expect("phonetic"),
    )
}

#[test]
fn prosody_alone_changes_phonetic_not_core() {
    let bare = Atom::new(0x0002, 0, 0, 0);
    let tf = Atom::new(0x0002, 0, 0, 0x01);
    let (core_bare, phon_bare) = both(bare);
    let (core_tf, phon_tf) = both(tf);
    assert_eq!(core_bare, core_tf);
    assert_ne!(phon_bare, phon_tf);
}

#[test]
fn base_marks_and_flags_each_change_both_hashes() {
    let reference = Atom::new(0x0002, 0, 0, 0); // BEH
    let variants = [
        Atom::new(0x0001, 0, 0, 0),      // base: ALEF
        Atom::new(0x0002, 0x0001, 0, 0), // marks: FATHA
        Atom::new(0x0001, 0, 0x01, 0),   // flags: ALEF+HAMZA_ABOVE
    ];
    let (core_ref, phon_ref) = both(reference);
    for variant in variants {
        let (core, phon) = both(variant);
        assert_ne!(core, core_ref, "CoreHash must commit to {variant:?}");
        assert_ne!(phon, phon_ref, "PhoneticHash must commit to {variant:?}");
    }
}
