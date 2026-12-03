#!/usr/bin/env python3
"""gates.py — بوابة الجودة الموحدة G1..G10 لمشروع ضاد. يصدِر out/gates.json صالحًا.
أمثلة:
  python3 tools/gates.py --snapshot-only
  python3 tools/gates.py --crate ../dhad-v2 --package ../DHAD-BOOTSTRAP --verify ../DHAD-BOOTSTRAP/verify \\
      --changed "src/validate.rs"
"""
import argparse, hashlib, json, os, shutil, subprocess, sys, time, platform
ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
OUT, LOGS = os.path.join(ROOT, 'out'), os.path.join(ROOT, 'out', 'logs')
os.makedirs(LOGS, exist_ok=True)

def sha(path):
    h = hashlib.sha256()
    with open(path, 'rb') as f:
        for c in iter(lambda: f.read(1 << 20), b''):
            h.update(c)
    return h.hexdigest()

def run(gates, gid, desc, log, argv, cwd=None, ok_exit=(0,)):
    t0 = time.time()
    print(f"== [{gid}] {desc}", flush=True)
    with open(os.path.join(LOGS, log), 'w', encoding='utf-8', errors='replace') as f:
        try:
            rc = subprocess.call(argv, cwd=cwd, stdout=f, stderr=subprocess.STDOUT)
        except FileNotFoundError as e:
            f.write(f"NOT FOUND: {e}\n"); rc = 127
    dur = round(time.time() - t0, 2)
    gates.append({"id": gid, "desc": desc, "argv": argv, "cwd": cwd or os.getcwd(),
                  "exit": rc, "ok": rc in ok_exit, "seconds": dur,
                  "log": f"out/logs/{log}", "sha256": sha(os.path.join(LOGS, log))})
    print("   " + ("PASS" if rc in ok_exit else f"FAIL rc={rc}") + f" ({dur}s)", flush=True)

def env_info():
    def v(cmd):
        try: return subprocess.check_output(cmd, text=True).strip().splitlines()[0]
        except Exception: return "N/A"
    return {"generated": time.strftime('%Y-%m-%dT%H:%M:%SZ', time.gmtime()),
            "os": platform.platform(), "python": platform.python_version(),
            "rustc": v(["rustc", "--version"]), "cargo": v(["cargo", "--version"]),
            "cli": v(["cargo", "clippy", "--version"])}

def main():
    ap = argparse.ArgumentParser()
    ap.add_argument('--crate'); ap.add_argument('--package'); ap.add_argument('--verify')
    ap.add_argument('--changed', default=''); ap.add_argument('--snapshot-only', action='store_true')
    ap.add_argument('--skip-mutants', action='store_true')
    a = ap.parse_args()
    gates, failed = [], False
    check = [sys.executable, os.path.join(ROOT, 'tools', 'check_manifest.py')]

    if not a.snapshot_only:
        if not a.crate: sys.exit("--crate مطلوب")
        run(gates, 'G1', 'fmt --check', 'g1_fmt.log', ['cargo', 'fmt', '--check'], cwd=a.crate)
        run(gates, 'G2', 'clippy -D warnings', 'g2_clippy.log',
            ['cargo', 'clippy', '--all-targets', '--', '-D', 'warnings'], cwd=a.crate)
        g3env = dict(os.environ)
        if a.verify: g3env['DHAD_VERIFY_DIR'] = a.verify
        t0 = time.time()
        with open(os.path.join(LOGS, 'g3_test_debug.log'), 'w') as f:
            rc = subprocess.call(['cargo', 'test'], cwd=a.crate, env=g3env, stdout=f, stderr=subprocess.STDOUT)
        gates.append({"id": "G3", "desc": "test (debug)", "argv": ["cargo", "test"],
                      "exit": rc, "ok": rc == 0, "seconds": round(time.time()-t0, 2),
                      "log": "out/logs/g3_test_debug.log", "sha256": sha(os.path.join(LOGS, 'g3_test_debug.log'))})
        print("   " + ("PASS" if rc == 0 else f"FAIL rc={rc}") + f" ({gates[-1]['seconds']}s)", flush=True)
        if a.verify:
            env = dict(os.environ, DHAD_VERIFY_DIR=a.verify)
            t0 = time.time()
            # G3 test(debug) يحتاج البيانات أيضًا — نفس البيئة

            with open(os.path.join(LOGS, 'g4_test_release.log'), 'w') as f:
                rc = subprocess.call(['cargo', 'test', '--release'], cwd=a.crate, env=env, stdout=f, stderr=subprocess.STDOUT)
            gates.append({"id": "G4", "desc": "test (release + verify data)", "argv": ["cargo", "test", "--release"],
                          "exit": rc, "ok": rc == 0, "seconds": round(time.time()-t0, 2),
                          "log": "out/logs/g4_test_release.log", "sha256": sha(os.path.join(LOGS, 'g4_test_release.log'))})
            run(gates, 'G5', 'oracle extended (ignored)', 'g5_oracle.log',
                ['cargo', 'test', '--release', '--', '--ignored'], cwd=a.crate)
            run(gates, 'G7', 'no-panic determinism 10x', 'g7_determinism.log',
                [sys.executable, os.path.join(ROOT, 'tools', 'determinism.py'), a.crate, a.verify], cwd=ROOT)
        if a.changed and not a.skip_mutants:
            files = [f for f in a.changed.split() if f.endswith('.rs') and (f.startswith('src/') or f.startswith('tests/'))]
            if not files:
                gates.append({"id": "G6", "desc": "mutants (changed .rs files)", "ok": None,
                              "note": "SKIP: no changed .rs files declared"})
                print("== [G6] SKIP (no changed .rs files)")
            else:
                argv = ['cargo', 'mutants', '--file', ','.join(files), '--timeout', '90', '--build-timeout', '240',
                        '--output', os.path.join(LOGS, 'mutants')]
                run(gates, 'G6', 'mutants (changed files)', 'g6_mutants.log', argv, cwd=a.crate)
        run(gates, 'G11', 'text lint (Arabic docs)', 'g11_textlint.log',
            [sys.executable, os.path.join(ROOT, 'tools', 'check-text.py'), '--strict'], cwd=ROOT)
        run(gates, 'G8', 'scope (git diff vs declared paths)', 'g8_scope.log',
            [sys.executable, os.path.join(ROOT, 'tools', 'scope_check.py'), a.crate, a.changed], cwd=ROOT)
    if a.package and os.path.exists(os.path.join(a.package, 'MANIFEST.sha256')):
        run(gates, 'G9', 'package manifest strict', 'g9_packaging.log', check + [a.package, '--strict'], cwd=ROOT)
    else:
        gates.append({"id": "G9", "desc": "package manifest strict", "ok": None, "exit": None,
                      "log": None, "note": "not applicable: no package passed (SKIP)"})
        print("== [G9] SKIP (no --package)")
    if a.verify and os.path.exists(os.path.join(ROOT, '..', 'DHAD-BOOTSTRAP', 'MANIFEST.sha256')):
        boot = os.path.abspath(os.path.join(ROOT, '..', 'DHAD-BOOTSTRAP'))
        allow = os.path.join(ROOT, 'tools', 'tier_a_exceptions.txt')
        argv = check + [boot] + (['--allow', allow] if os.path.exists(allow) else [])
        run(gates, 'G10', 'Tier A manifest (declared exceptions only)', 'g10_tierA.log', argv, cwd=ROOT)
    gates_all = all(g.get('ok') is not False for g in gates)
    data = {"session": "S0-governance", "env": env_info(), "gates": gates, "overall": "PASS" if gates_all else "FAIL"}
    with open(os.path.join(OUT, 'gates.json'), 'w', encoding='utf-8') as f:
        json.dump(data, f, ensure_ascii=False, indent=1)
    print("gates.json written · overall:", data["overall"])
    return 0 if gates_all else 1

if __name__ == '__main__':
    sys.exit(main())
