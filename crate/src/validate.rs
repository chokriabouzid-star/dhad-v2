//! المُحقِّق: كل الثوابت I01–I26 بترتيب أرقام القواعد (C1).
//!
//! الترتيب: I01/I02 ← I03 ← I04 ← I05 ← I06 ← I07 ← I10…I16 ← I17
//! ← I18…I21 ← I22 ← I23 (مشمولة في I03) ← I24 ← I25 ← I26.
//! أول فشل يوقف التحقق. I08/I09 مشمولتان في I04.

use crate::atom::Atom;
use crate::error::{DhadError, Rejected};
use crate::registry;

/// الحد الأقصى لعدد الذرّات في التيّار (C4).
pub const MAX_ATOMS: usize = 4_194_304;

/// التوليفات التسع الصالحة للعلامات (REV1 §3 / v1.3 §3.2).
pub const VALID_MARKS: [u16; 9] = [
    0x0000, 0x0001, 0x0002, 0x0004, 0x0008, 0x0010, 0x0011, 0x0012, 0x0014,
];
/// I04-v2: علم واحد على الأكثر، من {0,1,2,4,8}.
pub const VALID_FLAGS: [u8; 5] = [0x00, 0x01, 0x02, 0x04, 0x08];

pub const FLAG_HAMZA_ABOVE: u8 = 0x01;
pub const FLAG_HAMZA_BELOW: u8 = 0x02;
pub const FLAG_MADDA: u8 = 0x04;
pub const FLAG_WASLA: u8 = 0x08;

pub const TANWEEN_FATH: u8 = 0x01;
pub const TANWEEN_DAMM: u8 = 0x02;
pub const TANWEEN_KASR: u8 = 0x04;
pub const MADD_NORMAL: u8 = 0x08;
pub const MADD_EXTENDED: u8 = 0x10;
pub const SUPERSCRIPT_ALEF: u8 = 0x20;
pub const TANWEEN_MASK: u8 = TANWEEN_FATH | TANWEEN_DAMM | TANWEEN_KASR;
pub const MADD_MASK: u8 = MADD_NORMAL | MADD_EXTENDED;

pub const MARK_FATHA: u16 = 0x0001;
pub const MARK_DAMMA: u16 = 0x0002;
pub const MARK_KASRA: u16 = 0x0004;
pub const MARK_SUKUN: u16 = 0x0008;

/// الصنف المحايد في V2: البنيوية والأرقام فقط (C2).
pub const fn is_neutral(base: u16) -> bool {
    matches!(base, 0x0040..=0x0045 | 0x0100..=0x0109)
}

/// الحروف الصغيرة الخمس (D-05): تحمل marks لكن prosody فيها صفر (I16-v2).
pub const fn is_small(base: u16) -> bool {
    matches!(base, 0x010A..=0x010E)
}

/// صنف المدّ الطويل (R14): لا يشمل الصغائر.
pub const fn is_long_vowel(base: u16) -> bool {
    matches!(
        base,
        registry::ALEF | registry::WAW | registry::YEH | registry::ALEF_MAQSURA
    )
}

fn invalid_prosody(a: &Atom) -> DhadError {
    DhadError::InvalidProsody { prosody: a.prosody }
}

/// التحقق من ذرّة واحدة، بترتيب أرقام القواعد كما في v1.3.
pub fn validate_atom(a: &Atom) -> Result<(), DhadError> {
    // I01 / I02 — صلاحية Base ID (تشمل رفض 0x001D–0x001F و0x0023).
    if !registry::is_valid_base(a.base) {
        return Err(DhadError::UnmappedCodepoint { base: a.base });
    }

    // I03 — التوليفة من التسع؛ I23 مشمولة هنا (بتّات marks 5–15).
    if a.marks & 0xFFE0 != 0 || !VALID_MARKS.contains(&a.marks) {
        return Err(DhadError::InvalidMarkCombo { marks: a.marks });
    }

    // I04-v2 — A11/I04: القيم المسموحة {0,1,2,4,8}.
    if !VALID_FLAGS.contains(&a.flags) {
        return Err(DhadError::InvalidFlagCombo {
            base: a.base,
            flags: a.flags,
        });
    }

    // I05 — HAMZA_ABOVE على ALEF/WAW/YEH.
    if a.flags == FLAG_HAMZA_ABOVE
        && !matches!(a.base, registry::ALEF | registry::WAW | registry::YEH)
    {
        return Err(DhadError::InvalidFlagCombo {
            base: a.base,
            flags: a.flags,
        });
    }
    // I06 — HAMZA_BELOW على ALEF فقط.
    if a.flags == FLAG_HAMZA_BELOW && a.base != registry::ALEF {
        return Err(DhadError::InvalidFlagCombo {
            base: a.base,
            flags: a.flags,
        });
    }
    // I07 — MADDA على ALEF فقط.
    if a.flags == FLAG_MADDA && a.base != registry::ALEF {
        return Err(DhadError::InvalidFlagCombo {
            base: a.base,
            flags: a.flags,
        });
    }

    // I10 / I11 / I12 — تنافر التنوين الثلاثي.
    if a.prosody & TANWEEN_FATH != 0 && a.prosody & TANWEEN_DAMM != 0 {
        return Err(invalid_prosody(a));
    }
    if a.prosody & TANWEEN_FATH != 0 && a.prosody & TANWEEN_KASR != 0 {
        return Err(invalid_prosody(a));
    }
    if a.prosody & TANWEEN_DAMM != 0 && a.prosody & TANWEEN_KASR != 0 {
        return Err(invalid_prosody(a));
    }
    // I13 — لا MADD مع تنوين.
    if a.prosody & MADD_MASK != 0 && a.prosody & TANWEEN_MASK != 0 {
        return Err(invalid_prosody(a));
    }
    // I14 — لا MADD_NORMAL مع MADD_EXTENDED.
    if a.prosody & MADD_NORMAL != 0 && a.prosody & MADD_EXTENDED != 0 {
        return Err(invalid_prosody(a));
    }
    // I15 — MADD على صنف المدّ الطويل فقط (الصغائر خارجة، R14).
    if a.prosody & MADD_MASK != 0 && !is_long_vowel(a.base) {
        return Err(invalid_prosody(a));
    }
    // I16-v2 — المحايد أو الصغيرة ⇒ prosody == 0.
    if (is_neutral(a.base) || is_small(a.base)) && a.prosody != 0 {
        return Err(invalid_prosody(a));
    }

    // I17-v2 — المحايد وحده (لا الصغيرة) ⇒ marks == 0 (C2).
    if is_neutral(a.base) && a.marks != 0 {
        return Err(DhadError::InvalidMarkCombo { marks: a.marks });
    }

    // I18 / I19 / I20 — التنوين يستبعد حركته المقابلة.
    if a.prosody & TANWEEN_FATH != 0 && a.marks & MARK_FATHA != 0 {
        return Err(invalid_prosody(a));
    }
    if a.prosody & TANWEEN_DAMM != 0 && a.marks & MARK_DAMMA != 0 {
        return Err(invalid_prosody(a));
    }
    if a.prosody & TANWEEN_KASR != 0 && a.marks & MARK_KASRA != 0 {
        return Err(invalid_prosody(a));
    }
    // I21 — SUPERSCRIPT_ALEF يستبعد التنوين.
    if a.prosody & SUPERSCRIPT_ALEF != 0 && a.prosody & TANWEEN_MASK != 0 {
        return Err(invalid_prosody(a));
    }

    // I22 — reserved == 0.
    if a.reserved != 0 {
        return Err(DhadError::ReservedFieldNonZero {
            reserved: a.reserved,
        });
    }
    // I23 مشمولة في I03 أعلاه، فلا فحص مستقل لها.

    // I24 — لا SUKUN مع تنوين.
    if a.marks & MARK_SUKUN != 0 && a.prosody & TANWEEN_MASK != 0 {
        return Err(invalid_prosody(a));
    }
    // I25 — بتّا prosody ‏6–7 محجوزان (R2: 0x40 ليس تنوينًا مفتوحًا).
    if a.prosody & 0xC0 != 0 {
        return Err(invalid_prosody(a));
    }

    // I26 — WASLA على ALEF فقط، وهو آخر فحص (C1).
    if a.flags == FLAG_WASLA && a.base != registry::ALEF {
        return Err(DhadError::InvalidFlagCombo {
            base: a.base,
            flags: a.flags,
        });
    }

    Ok(())
}

/// التحقق من تيّار كامل؛ يُرجع أوّل خطأ مع فهرسه، ويفرض `MAX_ATOMS`.
pub fn validate_stream(atoms: &[Atom]) -> Result<(), Rejected> {
    if atoms.len() > MAX_ATOMS {
        return Err(Rejected {
            index: None,
            error: DhadError::InputTooLarge { len: atoms.len() },
        });
    }
    for (i, a) in atoms.iter().enumerate() {
        validate_atom(a).map_err(|error| Rejected {
            index: Some(i),
            error,
        })?;
    }
    Ok(())
}
