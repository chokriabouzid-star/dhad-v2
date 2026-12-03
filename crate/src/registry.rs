//! سجل Base ID (REV1 §3 + I01 الموسَّع بالصغائر 0x010A–0x010E).
//! لا تحويل من Unicode هنا (K1-a لا تشمل خط UTF-8).

pub const ALEF: u16 = 0x0001;
pub const WAW: u16 = 0x001B;
pub const YEH: u16 = 0x001C;
pub const HAMZA: u16 = 0x0020;
pub const TEH_MARBUTA: u16 = 0x0021;
pub const ALEF_MAQSURA: u16 = 0x0022;
/// محجوز ومرفوض في K1-a (I01 بحسب بريف K1-a). REV1 §3 يقول «باقٍ في السجل» — تعارض مُبلَّغ.
pub const ALEF_WASLA_RESERVED: u16 = 0x0023;

/// `true` إن كانت القاعدة صالحة وفق I01 في K1-a.
pub const fn is_valid_base(base: u16) -> bool {
    matches!(
        base,
        0x0001..=0x001C      // الأبجدية الأساسية
        | 0x0020..=0x0022    // الوحدات الإملائية (بلا 0x0023)
        | 0x0040..=0x0045    // البنيوية
        | 0x0100..=0x010E    // الأرقام والصغائر
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn valid_ranges() {
        assert!(is_valid_base(ALEF));
        assert!(is_valid_base(YEH));
        assert!(is_valid_base(HAMZA));
        assert!(is_valid_base(ALEF_MAQSURA));
        assert!(is_valid_base(0x0040));
        assert!(is_valid_base(0x0045));
        assert!(is_valid_base(0x0100));
        assert!(is_valid_base(0x0109));
        assert!(is_valid_base(0x010A));
        assert!(is_valid_base(0x010E));
    }

    #[test]
    fn invalid_ranges() {
        assert!(!is_valid_base(0x0000));
        assert!(!is_valid_base(ALEF_WASLA_RESERVED));
        assert!(!is_valid_base(0x001D));
        assert!(!is_valid_base(0x001F));
        assert!(!is_valid_base(0x0030));
        assert!(!is_valid_base(0x0046));
        assert!(!is_valid_base(0x010F));
        assert!(!is_valid_base(0xFFFF));
    }
}
