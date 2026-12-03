//! أخطاء كتالوج REV1 §9 بأسمائها المعتمدة.
//! C4: الاسم الهندسي السابق `StreamTooLong` سُحب لصالح `InputTooLarge`.

use core::fmt;

/// خطأ تحقّق واحد على ذرّة أو على التيّار.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DhadError {
    /// I01 — القاعدة خارج السجل الصالح (يشمل 0x0023 المحجوز).
    UnmappedCodepoint { base: u16 },
    /// I22 — الحقل المحجوز ليس صفرًا.
    ReservedFieldNonZero { reserved: u16 },
    /// I03 / I17 / I23 — توليفة علامات غير صالحة أو علامات على محايد.
    InvalidMarkCombo { marks: u16 },
    /// I04-v2 / I05 / I06 / I07 / I26 — علم غير صالح أو غير مسموح على هذه القاعدة.
    InvalidFlagCombo { base: u16, flags: u8 },
    /// I10–I16 / I18–I21 / I24 / I25 — خرق قواعد الإيقاع.
    InvalidProsody { prosody: u8 },
    /// C4 — تجاوز `MAX_ATOMS` (لا يُنتج هاشًا).
    InputTooLarge { len: usize },
}

impl DhadError {
    /// الاسم المعتمد في كتالوج REV1 §9.
    pub const fn name(&self) -> &'static str {
        match self {
            Self::UnmappedCodepoint { .. } => "UnmappedCodepoint",
            Self::ReservedFieldNonZero { .. } => "ReservedFieldNonZero",
            Self::InvalidMarkCombo { .. } => "InvalidMarkCombo",
            Self::InvalidFlagCombo { .. } => "InvalidFlagCombo",
            Self::InvalidProsody { .. } => "InvalidProsody",
            Self::InputTooLarge { .. } => "InputTooLarge",
        }
    }
}

impl fmt::Display for DhadError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnmappedCodepoint { base } => write!(f, "{} base=0x{base:04X}", self.name()),
            Self::ReservedFieldNonZero { reserved } => {
                write!(f, "{} reserved=0x{reserved:04X}", self.name())
            }
            Self::InvalidMarkCombo { marks } => write!(f, "{} marks=0x{marks:04X}", self.name()),
            Self::InvalidFlagCombo { base, flags } => {
                write!(f, "{} base=0x{base:04X} flags=0x{flags:02X}", self.name())
            }
            Self::InvalidProsody { prosody } => {
                write!(f, "{} prosody=0x{prosody:02X}", self.name())
            }
            Self::InputTooLarge { len } => write!(f, "{} len={len}", self.name()),
        }
    }
}

/// رفض تيّار: الخطأ مع فهرس الذرّة (0-based) إن وُجد.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rejected {
    pub index: Option<usize>,
    pub error: DhadError,
}

impl fmt::Display for Rejected {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.index {
            Some(i) => write!(f, "atom[{i}]: {}", self.error),
            None => write!(f, "stream: {}", self.error),
        }
    }
}
