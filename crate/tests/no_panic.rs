//! لا panic لأي مدخل: مولّد عشوائي ثابت البذرة (xorshift64*) على آلاف الذرّات.
//! التحقّق الثانوي (oracle) يُعيد التحقق من كل قاعدة I01–I26 بجدول مستقل عن الكود.
//! يشمل prosody كاملًا وmarks المتطرفة (K1-ب، البوابة 2 §7).

use dhad_v2::{Atom, core_hash_v2, phonetic_hash_v2, validate_atom, validate_stream};

struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.0 = x;
        x.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }
    fn u16(&mut self) -> u16 {
        (self.next() >> 16) as u16
    }
    fn u8(&mut self) -> u8 {
        (self.next() >> 24) as u8
    }
}

/// oracle مستقل (جدول صريح، لا يعتمد على كود validate).
fn oracle_ok(a: &Atom) -> bool {
    let base_ok =
        matches!(a.base, 0x0001..=0x001C | 0x0020..=0x0022 | 0x0040..=0x0045 | 0x0100..=0x010E);
    let marks_ok = matches!(
        a.marks,
        0x00 | 0x01 | 0x02 | 0x04 | 0x08 | 0x10 | 0x11 | 0x12 | 0x14
    );
    let flags_ok = match a.flags {
        0x00 => true,
        0x01 => matches!(a.base, 0x0001 | 0x001B | 0x001C),
        0x02 | 0x04 | 0x08 => a.base == 0x0001,
        _ => false,
    };
    let neutral = matches!(a.base, 0x0040..=0x0045 | 0x0100..=0x0109);
    let small = matches!(a.base, 0x010A..=0x010E);
    let neutral_marks_ok = !neutral || a.marks == 0;

    let p = a.prosody;
    let tanween = p & 0x07;
    let prosody_ok = tanween.count_ones() <= 1
        && !(p & 0x18 != 0 && tanween != 0)
        && !(p & 0x08 != 0 && p & 0x10 != 0)
        && !(p & 0x18 != 0 && !matches!(a.base, 0x0001 | 0x001B | 0x001C | 0x0022))
        && !((neutral || small) && p != 0)
        && !(p & 0x01 != 0 && a.marks & 0x0001 != 0)
        && !(p & 0x02 != 0 && a.marks & 0x0002 != 0)
        && !(p & 0x04 != 0 && a.marks & 0x0004 != 0)
        && !(p & 0x20 != 0 && tanween != 0)
        && !(a.marks & 0x0008 != 0 && tanween != 0)
        && p & 0xC0 == 0;

    base_ok && marks_ok && flags_ok && neutral_marks_ok && prosody_ok && a.reserved == 0
}

#[test]
fn random_atoms_never_panic_and_agree_with_oracle() {
    let mut rng = Rng(0x00D4_AD5E_ED01_u64);
    let mut accepted = 0usize;
    for _ in 0..200_000 {
        // قيم مختارة لتغطية الحدود + قيم عشوائية كاملة
        let base = match rng.next() % 4 {
            0 => rng.u16() % 0x0120,
            1 => [
                0x0001, 0x001B, 0x001C, 0x0020, 0x0022, 0x0023, 0x0002, 0x010E, 0x010F,
            ][(rng.next() % 9) as usize],
            _ => rng.u16(),
        };
        let marks = if rng.next().is_multiple_of(2) {
            [0x00, 0x01, 0x02, 0x04, 0x08, 0x10, 0x11, 0x12, 0x14][(rng.next() % 9) as usize]
        } else {
            rng.u16()
        };
        let flags = if rng.next().is_multiple_of(2) {
            [0u8, 1, 2, 4, 8][(rng.next() % 5) as usize]
        } else {
            rng.u8()
        };
        let reserved = if rng.next().is_multiple_of(8) {
            rng.u16()
        } else {
            0
        };
        let prosody = match rng.next() % 4 {
            0 | 1 => {
                [0x00, 0x01, 0x02, 0x04, 0x08, 0x10, 0x20, 0x11, 0x22][(rng.next() % 9) as usize]
            }
            2 => rng.u8() % 0x40,
            _ => rng.u8(),
        };
        let a = Atom {
            base,
            marks,
            flags,
            prosody,
            reserved,
        };
        let got = validate_atom(&a).is_ok();
        assert_eq!(got, oracle_ok(&a), "disagreement on {a:?}");
        if got {
            accepted += 1;
        }
    }
    assert!(
        accepted > 1000,
        "generator must produce valid atoms too (got {accepted})"
    );
}

#[test]
fn random_streams_never_panic_in_hash_or_validation() {
    let mut rng = Rng(0xBAD5_EED5_0000_0001);
    for _ in 0..200 {
        let n = (rng.next() % 5000) as usize;
        let mut v = Vec::with_capacity(n);
        for _ in 0..n {
            v.push(Atom::from_bytes([
                rng.u8(),
                rng.u8(),
                rng.u8(),
                rng.u8(),
                rng.u8(),
                rng.u8(),
                rng.u8(),
                rng.u8(),
            ]));
        }
        // لا panic، ونتيجة متّسقة: إن قُبل التيّار كله فالهاشان يُحسبان، وإلا يُرفض بفهرس
        match validate_stream(&v) {
            Ok(()) => {
                assert!(core_hash_v2(&v).is_ok());
                assert!(phonetic_hash_v2(&v).is_ok());
            }
            Err(r) => {
                assert!(r.index.is_some());
                assert!(core_hash_v2(&v).is_err());
                assert!(phonetic_hash_v2(&v).is_err());
            }
        }
    }
}

#[test]
fn empty_and_single_edge_streams() {
    assert!(core_hash_v2(&[]).is_ok());
    assert!(phonetic_hash_v2(&[]).is_ok());
    assert!(validate_stream(&[]).is_ok());
}
