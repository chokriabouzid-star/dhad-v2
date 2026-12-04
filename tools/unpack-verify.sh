#!/usr/bin/env bash
# unpack-verify.sh — يفكّ المدونة إن لزم، ثم **يفحص البصمة دائمًا** (D-08).
set -eu
cd "$(dirname "${BASH_SOURCE[0]}")/.."
if [ ! -f verify/k1b-corpus-diff.tsv ]; then
  xz -T0 -dc verify/full/k1b-corpus-diff.tsv.xz > verify/k1b-corpus-diff.tsv
fi
( cd verify && sha256sum -c full/k1b-corpus-diff.tsv.sha256 )
