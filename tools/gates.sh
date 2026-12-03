#!/usr/bin/env bash
# غلاف رقيق: كل المنطق في tools/gates.py (JSON صالح ومصرَّح).
set -u
exec python3 "$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)/gates.py" "$@"
