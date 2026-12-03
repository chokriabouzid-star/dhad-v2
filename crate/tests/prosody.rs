//! اختبار سلبي لكل قاعدة إيقاع I10–I16 وI18–I21 وI24 وI25 (K1-ب، البوابة 2 §4).
//! وكل رفض يجب أن يحمل الاسم `InvalidProsody` وفهرس الذرّة.

use dhad_v2::{Atom, DhadError, MAX_ATOMS, validate_atom, validate_stream};

fn assert_invalid_prosody(atom: Atom, rule: &str) {
    let err = validate_atom(&atom).expect_err(rule);
    assert_eq!(
        err,
        DhadError::InvalidProsody {
            prosody: atom.prosody
        },
        "{rule}"
    );
    let stream = [Atom::new(0x0001, 0, 0, 0), atom];
    let rejected = validate_stream(&stream).expect_err(rule);
    assert_eq!(rejected.index, Some(1), "{rule} atom index");
    assert_eq!(rejected.error.name(), "InvalidProsody", "{rule} name");
}

#[test]
fn i10_i11_i12_tanween_mutual_exclusion() {
    assert_invalid_prosody(Atom::new(0x0002, 0, 0, 0x01 | 0x02), "I10 TF+TD");
    assert_invalid_prosody(Atom::new(0x0002, 0, 0, 0x01 | 0x04), "I11 TF+TK");
    assert_invalid_prosody(Atom::new(0x0002, 0, 0, 0x02 | 0x04), "I12 TD+TK");
}

#[test]
fn i13_madd_not_with_tanween() {
    assert_invalid_prosody(Atom::new(0x0001, 0, 0, 0x08 | 0x01), "I13 MADD+TF");
    assert_invalid_prosody(Atom::new(0x0001, 0, 0, 0x10 | 0x02), "I13 MADD_EXT+TD");
}

#[test]
fn i14_madd_normal_not_with_extended() {
    assert_invalid_prosody(Atom::new(0x0001, 0, 0, 0x08 | 0x10), "I14");
}

#[test]
fn i15_madd_requires_long_vowel_class() {
    assert_invalid_prosody(Atom::new(0x0002, 0, 0, 0x08), "I15 BEH");
    assert_invalid_prosody(Atom::new(0x010A, 0, 0, 0x08), "I15 small (R14)");
    for base in [0x0001, 0x001B, 0x001C, 0x0022] {
        assert!(
            validate_atom(&Atom::new(base, 0, 0, 0x08)).is_ok(),
            "base {base:#X}"
        );
    }
}

#[test]
fn i16_neutral_and_small_require_zero_prosody() {
    for base in [0x0040, 0x0045, 0x0100, 0x0109] {
        assert_invalid_prosody(Atom::new(base, 0, 0, 0x01), "I16 neutral");
    }
    for base in [0x010A, 0x010E] {
        assert_invalid_prosody(Atom::new(base, 0, 0, 0x20), "I16 small");
    }
    // marks مسموحة على الصغيرة (I17-v2)، لكن prosody يجب أن يبقى صفرًا.
    assert!(validate_atom(&Atom::new(0x010A, 0x0001, 0, 0)).is_ok());
}

#[test]
fn i18_i19_i20_tanween_excludes_matching_vowel() {
    assert_invalid_prosody(Atom::new(0x0002, 0x0001, 0, 0x01), "I18 TF+FATHA");
    assert_invalid_prosody(Atom::new(0x0002, 0x0002, 0, 0x02), "I19 TD+DAMMA");
    assert_invalid_prosody(Atom::new(0x0002, 0x0004, 0, 0x04), "I20 TK+KASRA");
}

#[test]
fn i21_superscript_alef_excludes_tanween() {
    assert_invalid_prosody(Atom::new(0x0002, 0, 0, 0x20 | 0x01), "I21");
    assert!(validate_atom(&Atom::new(0x0002, 0, 0, 0x20)).is_ok());
}

#[test]
fn i24_sukun_excludes_tanween() {
    assert_invalid_prosody(Atom::new(0x0002, 0x0008, 0, 0x01), "I24");
}

#[test]
fn i25_reserved_prosody_bits_are_zero() {
    assert_invalid_prosody(Atom::new(0x0002, 0, 0, 0x40), "I25 bit6 (R2)");
    assert_invalid_prosody(Atom::new(0x0002, 0, 0, 0x80), "I25 bit7");
}

#[test]
fn c4_input_too_large_boundary() {
    assert_eq!(MAX_ATOMS, 4_194_304);
    let at_limit = vec![Atom::new(0x0001, 0, 0, 0); MAX_ATOMS];
    assert!(validate_stream(&at_limit).is_ok());
    let mut over = at_limit;
    over.push(Atom::new(0x0001, 0, 0, 0));
    let rejected = validate_stream(&over).expect_err("MAX_ATOMS + 1");
    assert_eq!(rejected.index, None);
    assert_eq!(
        rejected.error,
        DhadError::InputTooLarge { len: MAX_ATOMS + 1 }
    );
    assert_eq!(rejected.error.name(), "InputTooLarge");
}
