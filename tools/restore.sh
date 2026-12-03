#!/usr/bin/env bash
# restore.sh — استعادة البيئة بعد مسحها (افتراض المسح دائم). يطبع out/env.json.
set -u
REPO="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
mkdir -p "$REPO/out/logs"
echo "== 1) Rust toolchain (rust-toolchain.toml من المستودع)"
if [ ! -x "$HOME/.cargo/bin/rustc" ]; then
  curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs \
    | sh -s -- -y --profile minimal --component rustfmt --component clippy
fi
# shellcheck disable=SC1091
. "$HOME/.cargo/env" 2>/dev/null || true
echo "== 2) git identity (بالأمر لا بالإعداد العام)"
export GIT_AUTHOR_NAME="${GIT_AUTHOR_NAME:-Executor}"
export GIT_AUTHOR_EMAIL="${GIT_AUTHOR_EMAIL:-executor@dhad.local}"
echo "== 3) cargo fetch (تثبيت الاعتماديات من Cargo.lock إن وجد)"
if [ -f "$REPO/../dhad-v2/Cargo.toml" ]; then (cd "$REPO/../dhad-v2" && cargo fetch || true); fi
echo "== 4) env.json"
python3 - "$REPO" <<'PY'
import json, os, platform, subprocess, sys, time
repo = sys.argv[1]
def v(cmd):
    try: return subprocess.check_output(cmd, text=True, stderr=subprocess.DEVNULL).strip().splitlines()[0]
    except Exception: return "N/A"
data = {"generated": time.strftime('%Y-%m-%dT%H:%M:%SZ', time.gmtime()),
        "os": platform.platform(), "machine": platform.machine(),
        "python": platform.python_version(), "shell": os.environ.get("SHELL", "?"),
        "rustc": v(["rustc", "--version"]), "cargo": v(["cargo", "--version"]),
        "clippy": v(["cargo", "clippy", "--version"]), "rustfmt": v(["rustfmt", "--version"]),
        "git": v(["git", "--version"]), "mutants": v(["cargo", "mutants", "--version"]),
        "cwd": os.getcwd()}
os.makedirs(os.path.join(repo, "out"), exist_ok=True)
with open(os.path.join(repo, "out", "env.json"), "w", encoding="utf-8") as f:
    json.dump(data, f, ensure_ascii=False, indent=1)
print(json.dumps(data, ensure_ascii=False, indent=1))
PY
echo "== done. الخطوة التالية: tools/gates.sh --snapshot-only"
