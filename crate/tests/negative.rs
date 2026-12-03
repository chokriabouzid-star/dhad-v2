//! اختبارات سلبية: كل مادة منفّذة لها رفض مسمّى بالخطأ الصحيح وفهرس الذرّة.
use dhad_v2::{Atom, DhadError, core_hash_v2, validate_atom, validate_stream};

fn err(a: Atom) -> DhadError {
    validate_atom(&a).expect_err("expected rejection")
}

// I01 — السجل
#[test]
fn i01_wasla_0023_rejected() {
    assert_eq!(
        err(Atom::new(0x0023, 0, 0, 0)),
        DhadError::UnmappedCodepoint { base: 0x0023 }
    );
}
#[test]
fn i01_reserved_gap_1d_1f_rejected() {
    for b in [0x001D, 0x001E, 0x001F, 0x010F, 0x0000] {
        assert_eq!(
            err(Atom::new(b, 0, 0, 0)),
            DhadError::UnmappedCodepoint { base: b }
        );
    }
}
#[test]
fn i01_wasla_rejected_even_at_stream_level_with_index() {
    let s = [Atom::new(0x0001, 0, 0, 0), Atom::new(0x0023, 0, 0, 0)];
    let r = validate_stream(&s).expect_err("must reject");
    assert_eq!(r.index, Some(1));
    assert_eq!(r.error.name(), "UnmappedCodepoint");
}

// I22 — الحقل المحجوز
#[test]
fn i22_reserved_nonzero_rejected() {
    let a = Atom {
        base: 1,
        marks: 0,
        flags: 0,
        prosody: 0,
        reserved: 1,
    };
    assert_eq!(err(a), DhadError::ReservedFieldNonZero { reserved: 1 });
    assert_eq!(err(a).name(), "ReservedFieldNonZero");
}

// I03 / I23 — العلامات
#[test]
fn i03_invalid_mark_combo_rejected() {
    // كسرة+فتحة (0x0005) ليست من التسع
    assert_eq!(
        err(Atom::new(2, 0x0005, 0, 0)),
        DhadError::InvalidMarkCombo { marks: 0x0005 }
    );
    // تكرار بت (فتحة مرتين) لا يُكتب إلا 0x0001
    assert_eq!(
        err(Atom::new(2, 0x0003, 0, 0)),
        DhadError::InvalidMarkCombo { marks: 0x0003 }
    );
}
#[test]
fn i23_reserved_mark_bits_rejected() {
    assert_eq!(
        err(Atom::new(2, 0x0020, 0, 0)),
        DhadError::InvalidMarkCombo { marks: 0x0020 }
    );
    assert_eq!(
        err(Atom::new(2, 0x8000, 0, 0)),
        DhadError::InvalidMarkCombo { marks: 0x8000 }
    );
}

// I04-v2 — علم واحد من {0,1,2,4,8}
#[test]
fn i04_multibit_or_unknown_flags_rejected() {
    for f in [0x03u8, 0x05, 0x09, 0x0A, 0x0C, 0x10, 0x80, 0xFF] {
        assert_eq!(
            err(Atom::new(1, 0, f, 0)),
            DhadError::InvalidFlagCombo { base: 1, flags: f },
            "flags {f:#x}"
        );
    }
}

// I05 — HAMZA_ABOVE على ALEF/WAW/YEH فقط
#[test]
fn i05_hamza_above_on_hamza_rejected() {
    assert_eq!(
        err(Atom::new(0x0020, 0, 0x01, 0)),
        DhadError::InvalidFlagCombo {
            base: 0x0020,
            flags: 0x01
        }
    );
}
#[test]
fn i05_hamza_above_on_beh_rejected() {
    assert_eq!(
        err(Atom::new(0x0002, 0, 0x01, 0)),
        DhadError::InvalidFlagCombo {
            base: 0x0002,
            flags: 0x01
        }
    );
}
#[test]
fn i05_hamza_above_on_waw_yeh_accepted() {
    assert!(validate_atom(&Atom::new(0x001B, 0, 0x01, 0)).is_ok());
    assert!(validate_atom(&Atom::new(0x001C, 0, 0x01, 0)).is_ok());
}

// I06 — HAMZA_BELOW على ALEF فقط
#[test]
fn i06_hamza_below_on_waw_rejected() {
    assert_eq!(
        err(Atom::new(0x001B, 0, 0x02, 0)),
        DhadError::InvalidFlagCombo {
            base: 0x001B,
            flags: 0x02
        }
    );
}
#[test]
fn i06_hamza_below_on_alef_accepted() {
    assert!(validate_atom(&Atom::new(0x0001, 0, 0x02, 0)).is_ok());
}

// I07 — MADDA على ALEF فقط
#[test]
fn i07_madda_on_beh_rejected() {
    assert_eq!(
        err(Atom::new(0x0002, 0, 0x04, 0)),
        DhadError::InvalidFlagCombo {
            base: 0x0002,
            flags: 0x04
        }
    );
}
#[test]
fn i07_madda_on_alef_accepted() {
    assert!(validate_atom(&Atom::new(0x0001, 0, 0x04, 0)).is_ok());
}

// I26 — WASLA على ALEF فقط (0x0023 مرفوض قبلها بـI01)
#[test]
fn i26_wasla_flag_on_beh_rejected() {
    assert_eq!(
        err(Atom::new(0x0002, 0, 0x08, 0)),
        DhadError::InvalidFlagCombo {
            base: 0x0002,
            flags: 0x08
        }
    );
}
#[test]
fn i26_wasla_flag_on_alef_accepted() {
    assert!(validate_atom(&Atom::new(0x0001, 0, 0x08, 0)).is_ok());
}

// الهاش يرفض التيّار غير الصالح ولا يحسب هاشًا
#[test]
fn core_hash_refuses_invalid_stream_with_index() {
    let s = [Atom::new(0x0001, 0, 0, 0), Atom::new(0x0002, 0, 0x04, 0)];
    let r = core_hash_v2(&s).expect_err("must refuse");
    assert_eq!(r.index, Some(1));
    assert_eq!(r.error.name(), "InvalidFlagCombo");
}

// الترميز 8 بايت LE
#[test]
fn atom_bytes_are_le_and_roundtrip() {
    let a = Atom::new(0x010A, 0x0014, 0x08, 0x20);
    let b = a.to_bytes();
    assert_eq!(b, [0x0A, 0x01, 0x14, 0x00, 0x08, 0x20, 0x00, 0x00]);
    assert_eq!(Atom::from_bytes(b), a);
}

#[test]
fn prosody_never_changes_core_hash() {
    let a = core_hash_v2(&[Atom::new(0x0002, 0, 0, 0)]).unwrap();
    let b = core_hash_v2(&[Atom::new(0x0002, 0, 0, 0x20)]).unwrap();
    assert_eq!(a, b);
}
