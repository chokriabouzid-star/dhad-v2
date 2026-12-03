#![allow(dead_code)]
use dhad_v2::atom::Atom;

/// يحلل "b,m,f,p" hex (أو "-" للتيّار الفارغ) إلى ذرّات.
pub fn parse_atoms(s: &str) -> Vec<Atom> {
    let s = s.trim();
    if s == "-" || s.is_empty() {
        return Vec::new();
    }
    s.split_whitespace()
        .map(|tok| {
            let p: Vec<&str> = tok.split(',').collect();
            assert_eq!(p.len(), 4, "bad atom token {tok}");
            let base = u16::from_str_radix(p[0], 16).expect("base hex");
            let marks = u16::from_str_radix(p[1], 16).expect("marks hex");
            let flags = u8::from_str_radix(p[2], 16).expect("flags hex");
            let prosody = u8::from_str_radix(p[3], 16).expect("prosody hex");
            Atom::new(base, marks, flags, prosody)
        })
        .collect()
}

/// أسطر البيانات (بلا تعليقات) مقسّمة بالتبويب: name, expected_hex, atoms.
pub fn data_lines(text: &'static str) -> Vec<(&'static str, &'static str, &'static str)> {
    text.lines()
        .filter(|l| !l.trim().is_empty() && !l.starts_with('#'))
        .map(|l| {
            let mut it = l.split('\t');
            (it.next().unwrap(), it.next().unwrap(), it.next().unwrap())
        })
        .collect()
}
