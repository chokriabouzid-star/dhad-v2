#!/usr/bin/env python3
"""check-text.py — فاحص أخطاء نصية في الوثائق العربية.
يكشف: خلط عربي/لاتيني داخل كلمة، همزات شائعة، إلخ.
الاستعمال: python3 tools/check-text.py [--strict]
"""
import pathlib, re, sys

# أنماط خطأ مؤكدة (يجب أن تكون صفرًا)
HARD = {
    'حرف عربي+لاتيني داخل الكلمة': re.compile(r'[\u0621-\u064A]{1,3}[a-z]{2,}'),
    'كلمة لاتينية+عربي داخل الكلمة': re.compile(r'[a-z]{2,}[\u0621-\u064A]{1,3}'),
    'ذالك': re.compile(r'\bذالك\b'),
    'مسؤل': re.compile(r'\bمسؤل\b'),
    'هاذا': re.compile(r'\bهاذا\b'),
    'ال مكررة': re.compile(r'\bالال(?!(تزام|تقاء|تحاق|تباس))\w'),
    'ان شاء الله': re.compile(r'ان شاء الله'),
    'إنشاءإنشاء': re.compile(r'إنشاءإنشاء'),
}

# كلمات مشروعة تبدو كأخطاء (و/لـ + مصطلح تقني)
ALLOW = re.compile(r'^(و|ف|ل|لل|ب|ك|ال)?ـ?(prosody|parser|check|ORACLE|Display|work|PhoneticHash|CoreHash|marks|flags|tests?|cargo|git|README|fmt|clippy|PR|HTML|JSON|sha256sum|grep|xz|exit)$', re.I)

def main():
    strict = '--strict' in sys.argv
    files = [p for p in sorted(pathlib.Path('.').rglob('*.md'))
             if 'vendor' not in str(p) and '.git' not in str(p)]
    issues = []
    for p in files:
        for i, line in enumerate(p.read_text(encoding='utf-8', errors='replace').splitlines(), 1):
            if 'MERGE-004' in str(p):  # يصف الخطأ عمدًا
                continue
            for name, pat in HARD.items():
                for m in pat.finditer(line):
                    w = m.group()
                    if ALLOW.match(w): continue
                    issues.append((str(p), i, name, w, line.strip()[:70]))
    print(f"فحصتُ {len(files)} ملفًا — وجدتُ {len(issues)} ملاحظة")
    for it in issues[:20]:
        print(f"  {it[0]}:{it[1]}  [{it[2]}]  «{it[3]}»")
    if issues and strict:
        return 1
    return 0

if __name__ == '__main__':
    sys.exit(main())
