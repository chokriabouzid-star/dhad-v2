//! الذرّة: 8 بايت little-endian (REV1 §3 / v1.3 §3.1).
//! التحقق من الحقول كلها، ومنه prosody، يتم في `validate_atom`.

/// ذرّة مع حقولها بالترتيب.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Atom {
    pub base: u16,
    pub marks: u16,
    pub flags: u8,
    pub prosody: u8,
    pub reserved: u16,
}

impl Atom {
    /// حجم الترميز الثابت بالبايت.
    pub const SIZE: usize = 8;

    /// ذرّة بحقل محجوز صفري. لا تتحقق من شيء — استعمل `validate_atom`.
    pub const fn new(base: u16, marks: u16, flags: u8, prosody: u8) -> Self {
        Self {
            base,
            marks,
            flags,
            prosody,
            reserved: 0,
        }
    }

    /// الترميز: base(2) · marks(2) · flags(1) · prosody(1) · reserved(2)، كلها LE.
    pub fn to_bytes(self) -> [u8; Self::SIZE] {
        let b = self.base.to_le_bytes();
        let m = self.marks.to_le_bytes();
        let r = self.reserved.to_le_bytes();
        [b[0], b[1], m[0], m[1], self.flags, self.prosody, r[0], r[1]]
    }

    /// فكّ 8 بايت دون تحقق (التحقق عبر `validate_atom`).
    pub fn from_bytes(b: [u8; Self::SIZE]) -> Self {
        Self {
            base: u16::from_le_bytes([b[0], b[1]]),
            marks: u16::from_le_bytes([b[2], b[3]]),
            flags: b[4],
            prosody: b[5],
            reserved: u16::from_le_bytes([b[6], b[7]]),
        }
    }
}

/// تسلسل تيّار ذرّات: `n × 8` بايت.
pub fn serialize_stream(atoms: &[Atom]) -> Vec<u8> {
    let mut out = Vec::with_capacity(atoms.len() * Atom::SIZE);
    for a in atoms {
        out.extend_from_slice(&a.to_bytes());
    }
    out
}
