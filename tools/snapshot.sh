#!/usr/bin/env bash
# snapshot.sh — ينتج حزمة تسليم قابلة لإعادة الإنتاج: <out-dir>/Sx-OUTPUT.zip + repo.bundle + MANIFEST-OUT.
# الاستعمال: tools/snapshot.sh --name S0 --out /home/user/s1 [--extra <dir>]...
set -u
REPO="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
NAME="S0"; OUTDIR="/home/user/s1"; EXTRA=()
while [ $# -gt 0 ]; do
  case "$1" in --name) NAME="$2"; shift 2;; --out) OUTDIR="$2"; shift 2;; --extra) EXTRA+=("$2"); shift 2;; *) echo "bad arg $1"; exit 2;; esac
done
STAGE="$(mktemp -d)/$NAME-OUTPUT"; mkdir -p "$STAGE"
python3 - "$REPO" "$STAGE" "$NAME" "${EXTRA[@]}" <<'PY'
import hashlib, os, shutil, subprocess, sys
repo, stage, name, *extra = sys.argv[1:]
def sha(p):
    h = hashlib.sha256()
    with open(p, 'rb') as f:
        for c in iter(lambda: f.read(1 << 20), b''): h.update(c)
    return h.hexdigest()
# 1) المستودع (بدون .git؛ يُضمَّن تاريخه في bundle)
for item in os.listdir(repo):
    if item in ('.git',): continue
    src = os.path.join(repo, item); dst = os.path.join(stage, item)
    if os.path.isdir(src): shutil.copytree(src, dst, ignore=shutil.ignore_patterns('__pycache__', 'target', 'mutants'))
    else: shutil.copy2(src, dst)
# 2) إضافات اختيارية (crate، سجلات...)
for e in extra:
    if not os.path.isdir(e): continue
    dst = os.path.join(stage, os.path.basename(e.rstrip('/')))
    shutil.copytree(e, dst, ignore=shutil.ignore_patterns('target', 'mutants', '__pycache__'))
# 3) repo.bundle
bundle = os.path.join(stage, 'repo.bundle')
try:
    subprocess.run(['git', 'bundle', 'create', bundle, '--all'], cwd=repo, check=True,
                   stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
except Exception as e:
    print('WARN: bundle failed:', e)
# 4) MANIFEST-OUT
lines = []
for dp, dn, fn in os.walk(stage):
    dn[:] = [d for d in dn if d not in ('.git',)]
    for f in fn:
        p = os.path.join(dp, f); rel = os.path.relpath(p, stage).replace(os.sep, '/')
        if rel == 'MANIFEST-OUT.sha256': continue
        lines.append(f"{sha(p)}  {rel}")
open(os.path.join(stage, 'MANIFEST-OUT.sha256'), 'w').write("\n".join(sorted(lines)) + "\n")
print(f"staged {len(lines)} files")
PY
mkdir -p "$OUTDIR"
python3 - "$(dirname "$STAGE")" "$(basename "$STAGE")" "$OUTDIR/$NAME-OUTPUT.zip" <<'PYZ'
import os, sys, zipfile
base, name, out = sys.argv[1], sys.argv[2], sys.argv[3]
paths = []
for dp, dn, fn in os.walk(os.path.join(base, name)):
    dn.sort()
    for f in sorted(fn):
        paths.append(os.path.join(dp, f))
paths.sort()
with zipfile.ZipFile(out, 'w', zipfile.ZIP_DEFLATED) as z:
    for p in paths:
        rel = os.path.relpath(p, base).replace(os.sep, '/')
        zi = zipfile.ZipInfo(rel, date_time=(1980, 1, 1, 0, 0, 0))
        zi.compress_type = zipfile.ZIP_DEFLATED
        zi.external_attr = 0o644 << 16
        z.writestr(zi, open(p, 'rb').read())
print("wrote deterministic zip:", out)
PYZ
sha256sum "$OUTDIR/$NAME-OUTPUT.zip"
stat -c '%s bytes' "$OUTDIR/$NAME-OUTPUT.zip"
