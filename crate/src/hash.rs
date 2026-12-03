//! الهاشان في V2:
//!
//! - CoreHash V2: ‏base/marks/flags فقط.
//! - PhoneticHash V2: ‏CoreHash V2 الخام + prosody فقط.
//!
//! prosody وreserved خارج CoreHash؛ reserved خارج PhoneticHash أيضًا.
//! لا يُحسب أي هاش إلا على تيّار صالح.

use sha2::{Digest, Sha256};

use crate::atom::Atom;
use crate::error::Rejected;
use crate::validate::validate_stream;

pub const CORE_TAG_V2: &[u8] = b"DHAD-CORE-V2";
pub const PROSODY_TAG_V2: &[u8] = b"DHAD-PROSODY-V2";

/// CoreHash V2 بعد افتراض أن المتصل تحقّق من التيّار (داخلي).
fn core_hash_unchecked(atoms: &[Atom]) -> [u8; 32] {
    let n = u32::try_from(atoms.len()).unwrap_or(u32::MAX);
    let mut h = Sha256::new();
    h.update(CORE_TAG_V2);
    h.update(n.to_le_bytes());
    for a in atoms {
        h.update(a.base.to_le_bytes());
        h.update(a.marks.to_le_bytes());
        h.update([a.flags]);
    }
    h.finalize().into()
}

/// PhoneticHash V2 بعد افتراض التحقق (داخلي). `core` هو CoreHash V2 الخام.
fn phonetic_hash_unchecked(atoms: &[Atom], core: &[u8; 32]) -> [u8; 32] {
    let n = u32::try_from(atoms.len()).unwrap_or(u32::MAX);
    let mut h = Sha256::new();
    h.update(PROSODY_TAG_V2);
    h.update(core);
    h.update(n.to_le_bytes());
    for a in atoms {
        h.update([a.prosody]);
    }
    h.finalize().into()
}

/// CoreHash V2 لتيّار. يرفض أي تيّار غير صالح بالخطأ المسمّى وفهرسه.
pub fn core_hash_v2(atoms: &[Atom]) -> Result<[u8; 32], Rejected> {
    validate_stream(atoms)?;
    Ok(core_hash_unchecked(atoms))
}

/// PhoneticHash V2 لتيّار. يتحقق أولًا كـ`core_hash_v2`، ثم يلتزم بـCoreHash وprosody.
pub fn phonetic_hash_v2(atoms: &[Atom]) -> Result<[u8; 32], Rejected> {
    validate_stream(atoms)?;
    let core = core_hash_unchecked(atoms);
    Ok(phonetic_hash_unchecked(atoms, &core))
}

/// ترميز hex صغير بلا تبعيات.
pub fn to_hex(bytes: &[u8]) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut s = String::with_capacity(bytes.len() * 2);
    for &b in bytes {
        s.push(HEX[usize::from(b >> 4)] as char);
        s.push(HEX[usize::from(b & 0x0F)] as char);
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reserved_field_is_outside_both_formulas() {
        let a = Atom::new(0x0002, 0x0001, 0, 0x01);
        let mut b = a;
        b.reserved = 1;
        let core_a = core_hash_unchecked(&[a]);
        let core_b = core_hash_unchecked(&[b]);
        assert_eq!(core_a, core_b);
        assert_eq!(
            phonetic_hash_unchecked(&[a], &core_a),
            phonetic_hash_unchecked(&[b], &core_b)
        );
        // الواجهة العامة ترفض reserved غير الصفري قبل أي هاش.
        assert!(core_hash_v2(&[b]).is_err());
        assert!(phonetic_hash_v2(&[b]).is_err());
    }
}
