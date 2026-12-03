//! إغلاق ثغرتَي طفرة رصدتهما `cargo-mutants` في بوابة 2:
//! `serialize_stream` (3 طفرات بقيت) و`Display` للخطأين (طفرتان بقيتا).
//! الباقي من الطفرات الناجية بعد هذا الملف: `|`→`^` على أقنعة بتّات منفصلة (3 مُكافئة بالمبرهنة).

use dhad_v2::atom::serialize_stream;
use dhad_v2::error::Rejected;
use dhad_v2::{Atom, DhadError};

fn sample() -> Vec<Atom> {
    vec![
        Atom::new(0x0001, 0x0004, 0x02, 0x00),
        Atom::new(0x0002, 0x0011, 0x00, 0x01),
        Atom::new(0x010A, 0x0001, 0x00, 0x00),
    ]
}

#[test]
fn serialize_stream_is_exact_le_concatenation() {
    let atoms = sample();
    let bytes = serialize_stream(&atoms);
    assert_eq!(bytes.len(), atoms.len() * Atom::SIZE);
    for (a, chunk) in atoms.iter().zip(bytes.as_chunks::<{ Atom::SIZE }>().0) {
        assert_eq!(*chunk, a.to_bytes());
        assert_eq!(Atom::from_bytes(*chunk), *a);
    }
    // قيم متوقعة صريحة لأول ذرّة (base=0x0001 marks=0x0004 flags=0x02 prosody=0 reserved=0)
    assert_eq!(
        &bytes[..8],
        &[0x01, 0x00, 0x04, 0x00, 0x02, 0x00, 0x00, 0x00]
    );
    // الدالة ليست ثابتة: تحويل مدخل آخر يعطي بايتات أخرى
    assert_ne!(serialize_stream(&atoms[..1]), serialize_stream(&atoms));
    assert_ne!(serialize_stream(&[]), serialize_stream(&atoms[..1]));
}

#[test]
fn error_display_carries_name_and_fields() {
    let cases = [
        (
            DhadError::UnmappedCodepoint { base: 0x0023 },
            "UnmappedCodepoint base=0x0023",
        ),
        (
            DhadError::ReservedFieldNonZero { reserved: 0x0001 },
            "ReservedFieldNonZero reserved=0x0001",
        ),
        (
            DhadError::InvalidMarkCombo { marks: 0x0003 },
            "InvalidMarkCombo marks=0x0003",
        ),
        (
            DhadError::InvalidFlagCombo {
                base: 0x0002,
                flags: 0x01,
            },
            "InvalidFlagCombo base=0x0002 flags=0x01",
        ),
        (
            DhadError::InvalidProsody { prosody: 0x41 },
            "InvalidProsody prosody=0x41",
        ),
        (
            DhadError::InputTooLarge { len: 4_194_305 },
            "InputTooLarge len=4194305",
        ),
    ];
    for (err, expected) in cases {
        assert_eq!(err.to_string(), expected, "{err:?}");
    }
}

#[test]
fn rejected_display_carries_index_or_stream() {
    let with_index = Rejected {
        index: Some(7),
        error: DhadError::InvalidProsody { prosody: 0x41 },
    };
    assert_eq!(
        with_index.to_string(),
        "atom[7]: InvalidProsody prosody=0x41"
    );
    let stream = Rejected {
        index: None,
        error: DhadError::InputTooLarge { len: 4_194_305 },
    };
    assert_eq!(stream.to_string(), "stream: InputTooLarge len=4194305");
}
