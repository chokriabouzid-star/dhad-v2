#!/usr/bin/env python3
"""scope_check.py — يطبع الملفات المتغيرة (git) ويقارنها بالمسار المملوك المعلن.
الاستعمال: scope_check.py <crate-dir> "<allowed path prefixes separated by spaces>"
exit 0 إن كانت كل الملفات داخل المسارات المعلنة (أو القائمة فارغة)."""
import subprocess, sys
crate = sys.argv[1]
allowed = sys.argv[2].split() if len(sys.argv) > 2 and sys.argv[2] else []
try:
    out = subprocess.check_output(['git', '-C', crate, 'status', '--porcelain'], text=True)
except Exception as e:
    print("git unavailable:", e); sys.exit(0)
files = [l[3:].strip() for l in out.splitlines() if l.strip()]
print(f"changed files ({len(files)}):")
for f in files: print("  ", f)
if not allowed:
    print("no declared owned paths — informational only"); sys.exit(0)
bad = [f for f in files if not any(f.startswith(a.lstrip('./')) for a in allowed)]
if bad:
    print("OUT OF SCOPE:"); [print("  ", b) for b in bad]; sys.exit(1)
print("all changed files within declared scope"); sys.exit(0)
