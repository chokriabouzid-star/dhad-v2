#!/usr/bin/env bash
# unpack-verify.sh — يُعيد الملف الكبير من الأرشيف المضغوط ويتحقق من بصمته الأصلية.
set -eu
cd "$(dirname "${BASH_SOURCE[0]}")/.."
if [ -f verify/k1b-corpus-diff.tsv ]; then echo "موجود سلفًا"; exit 0; fi
xz -T0 -dc verify/full/k1b-corpus-diff.tsv.xz > verify/k1b-corpus-diff.tsv
( cd verify && sha256sum -c full/k1b-corpus-diff.tsv.sha256 )
