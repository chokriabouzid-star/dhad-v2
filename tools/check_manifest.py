#!/usr/bin/env python3
"""check_manifest.py — فحص MANIFEST.sha256 دون لمس الحزمة.
الاستعمال: check_manifest.py <package_root> [--json] [--strict]
- تخطي التعليقات والأسطر غير الصالحة (تُعدّ skippedLines).
- --strict: أي ملف زائد غير مذكور = فشل (افتراضي: يُسرد ولا يفشل).
- exit 0 فقط إن لم يوجد ملف مختلف أو مفقود (أو زائد في الوضع الصارم).
"""
import hashlib, json, os, sys

def sha(p):
    h = hashlib.sha256()
    with open(p, 'rb') as f:
        for ch in iter(lambda: f.read(1 << 20), b''):
            h.update(ch)
    return h.hexdigest()

def load_allow(path):
    """بيان استثناءات معلنة: سطر بصيغة sha256sum: "<expected_current_sha>  <relpath>"."""
    allow = {}
    if not path: return allow
    for raw in open(path, encoding='utf-8'):
        line = raw.strip()
        if not line or line.startswith('#'): continue
        parts = line.split('  ', 1)
        if len(parts) == 2 and len(parts[0]) == 64:
            allow[parts[1].strip()] = parts[0]
    return allow

def main():
    as_json = '--json' in sys.argv
    strict = '--strict' in sys.argv
    allow_path = None
    if '--allow' in sys.argv:
        i = sys.argv.index('--allow'); allow_path = sys.argv[i+1]
    args = [a for a in sys.argv[1:] if not a.startswith('--') and a != allow_path]
    allow = load_allow(allow_path)
    if not args:
        print("usage: check_manifest.py <package_root> [--json] [--strict]"); return 2
    root = os.path.abspath(args[0])
    man = os.path.join(root, 'MANIFEST.sha256')
    if not os.path.exists(man):
        print(f"FAIL: no MANIFEST.sha256 under {root}"); return 2
    bad, known, checked, skipped, listed = [], [], 0, 0, set()
    for raw in open(man, encoding='utf-8'):
        line = raw.rstrip('\n')
        if not line or line.lstrip().startswith('#'):
            skipped += 1; continue
        parts = line.split('  ', 1)
        if len(parts) != 2 or len(parts[0].strip()) != 64:
            skipped += 1; continue
        h, rel = parts[0].strip(), parts[1].strip().lstrip('*').lstrip('./')
        listed.add(rel)
        p = os.path.join(root, rel)
        checked += 1
        if not os.path.isfile(p):
            bad.append({'kind': 'MISSING', 'path': rel}); continue
        actual = sha(p)
        if actual != h:
            if rel in allow and allow[rel] == actual:
                known.append({'kind': 'KNOWN-DIFF', 'path': rel, 'actual': actual, 'expected': h})
            else:
                bad.append({'kind': 'DIFF', 'path': rel, 'actual': actual, 'expected': h})
    extra = []
    for dp, dn, fn in os.walk(root):
        dn[:] = [d for d in dn if d not in ('.git', 'target')]
        for f in fn:
            rel = os.path.relpath(os.path.join(dp, f), root).replace(os.sep, '/')
            if rel != 'MANIFEST.sha256' and rel not in listed:
                extra.append(rel)
    ok = not bad and (not strict or not extra)
    out = {'root': root, 'checked': checked, 'skipped_lines': skipped,
           'bad': bad, 'known': known, 'allow_used': len(allow),
           'extra_count': len(extra), 'extra_first': extra[:30],
           'strict': strict, 'ok': ok}
    if as_json:
        print(json.dumps(out, ensure_ascii=False, indent=1))
    else:
        print(f"CHECKED {checked} · SKIPPED {skipped} · BAD {len(bad)} · KNOWN {len(known)} · EXTRA {len(extra)}")
        for k in known[:10]:
            print('   KNOWN-DIFF (مُعلن):', k['path'])
        for b in bad[:25]:
            print('  ', b['kind'], b['path'], b.get('actual', ''), '!=', b.get('expected', ''))
        if extra[:5]: print('   extra (first 5):', extra[:5])
        print('RESULT:', 'PASS' if ok else 'FAIL')
    return 0 if ok else 1

if __name__ == '__main__':
    sys.exit(main())
