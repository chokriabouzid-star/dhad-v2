#!/usr/bin/env python3
"""determinism.py — G7: يشغّل مجموعة no-panic 10 مرات ويقارن بصمات الخرج بايتيًّا.
الاستعمال: determinism.py <crate-dir> <verify-dir>"""
import hashlib, os, re, subprocess, sys

def normalize(b: bytes) -> bytes:
    """إزالة ضجيج التوقيت وعدد الخيوط من خرج cargo test (ليس جزءًا من المنطق)."""
    s = b.decode('utf-8', 'replace')
    s = re.sub(r'finished in [0-9.]+s', 'finished in <T>', s)
    s = re.sub(r'Finished [^\n]*in [0-9.]+s', 'Finished <T>', s)
    s = re.sub(r'Running [^\n]*\(target[^)]*\)', 'Running <target>', s)
    s = re.sub(r'\(\d+\)', '(<tid>)', s)
    return s.encode('utf-8')
crate, verify = sys.argv[1], sys.argv[2]
hashes = []
for i in range(1, 11):
    p = subprocess.run(["cargo", "test", "--release", "--test", "no_panic"],
                       cwd=crate, env=dict(os.environ, DHAD_VERIFY_DIR=verify),
                       capture_output=True)
    h = hashlib.sha256(normalize(p.stdout + p.stderr)).hexdigest()
    hashes.append(h)
    print(f"run {i}: exit={p.returncode} sha256={h[:16]}")
    if p.returncode != 0:
        sys.stdout.buffer.write(p.stdout); sys.stderr.buffer.write(p.stderr)
        sys.exit(1)
if len(set(hashes)) == 1:
    print("STABLE: all 10 runs identical after timing normalization")
    sys.exit(0)
print(f"DRIFT: {len(set(hashes))} distinct outputs")
sys.exit(1)
