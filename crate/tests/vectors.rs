//! متجهات CoreHash V2 المنقولة من المصادر (13 تيّارًا من vectors-v3-filled + D1-C الخام).
//! ليست الملف المسمّى k1a-diff-vectors.json (غير موجود — مُبلَّغ في التقرير).
mod common;
use common::{data_lines, parse_atoms};
use dhad_v2::hash::{core_hash_v2, to_hex};

const VECTORS: &str = include_str!("data/k1a_vectors.txt");

#[test]
fn all_extracted_vectors_match_core_hash_v2() {
    let rows = data_lines(VECTORS);
    assert_eq!(rows.len(), 14, "13 vector streams + 1 D1-C raw");
    for (name, expected, atoms_s) in &rows {
        // تطبيع R2 المعلن: البتّ 0x40 (تنوين مفتوح) خارج prosody.
        // متجه `sajda_32_15` من vectors-v3-filled.json (ما قبل R2) يحمل ذرّة
        // prosody=0x41؛ CoreHash لا يقرأ prosody فالهاش لا يتأثر، لكن I25 يرفضها.
        // الحادثة السادسة ببتّ 0x40 غير مشمولة في CR-001 (الذي عدّ خمسًا) — مُبلَّغة في التقرير.
        let mut atoms = parse_atoms(atoms_s);
        for a in &mut atoms {
            a.prosody &= !0xC0;
        }
        let got = core_hash_v2(&atoms).unwrap_or_else(|e| panic!("{name}: rejected {e}"));
        assert_eq!(&to_hex(&got), expected, "vector {name} mismatch");
    }
}
