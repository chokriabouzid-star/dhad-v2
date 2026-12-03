# EVENTS — السجل الزمني (append-only)
التنسيق: `E<رقم> · <التاريخ> · <النوع> · <المرجع> · <التفاصيل> · <البصمة/الدليل>`

E1 · 2026-12-02T18:57Z · تهيئة · S1 · فكّ الحزمة وتشغيل `bootstrap_check.py` → PASS (524 ملفًا) · `out/logs/s0_*`
E2 · 2026-12-02T19:00Z · قياس · S1 · oracle مقابل v1.3 على 566,280: 46,318 اختلافًا/3 فئات (كما تنبّأ المراجع) · `s0_oracle-v13-stage0-baseline.log`
E3 · 2026-12-02T19:03Z · تنفيذ · S1 · تطبيق C1–C5 على `src/` (ترتيب، I17-v2، InputTooLarge، مُحقِّق ثانوي) · (ضمن SEAL-S1)
E4 · 2026-12-02T19:06Z · قياس · S1 · oracle فضاء 0.5 = 0 اختلاف · `s1_gate-evidence-nocapture.log`
E5 · 2026-12-02T19:09Z · قياس · S1 · بوابة 2: 26/26+5/5، 12,472/12,472، oracle 144,967,680 = 0 اختلاف · `s1_oracle-v13-full-prosody-gate2.log`
E6 · 2026-12-02T19:12Z · طفرات · S1 · 146: 136 قُتلت، 8 نجت → +formatting.rs → 5/5 قُتلت؛ 3 مكافئة، 2 غير صالحة · `s1_cargo-mutants-gate2*.log`
E7 · 2026-12-02T19:14Z · حادثة · S1 · إعادة فحص A: `work/qd/.git/index` مختلف (8692…/9574…) → `ENV-01` · `s1_bootstrap-check-after.log`
E8 · 2026-12-02T19:15Z · اكتشاف · S1 · `sajda_32_15` يحمل `prosody=0x41` (بتّ سادس 0x40) خارج CR-001 → `DELTAS D-04` · مسح كامل `vectors-v3.1-CR001.json`
E9 · 2026-12-02T19:16Z · حادثة · S1 · مرساة ALEF في `SESSION-01-TASK.md` 63 محرفًا مقابل 64 في `k1b-cases.json` → اعتماد الملف `[الملف يغلب النص]` · `s1_REPORT §5.3`
E10 · 2026-12-02T19:16Z · تسليم · S1 · `S1-OUTPUT.zip` sha256 `697a17d3…dceed` حجم 194KB · `MANIFEST-OUT` 87/87
E11 · 2026-12-02T20:01Z · قرار · D-01..D-03 · اعتماد المالك نظام التشغيل (رفض النسب، منع المراجع من الكود، تأجيل التوازي، تكليف المستشار استنساخًا أعمى) · رسالة المالك
E12 · 2026-12-02T20:05Z · تنفيذ · S0 · إصداق الحوكمة: `09-OPERATING-SYSTEM.md` + 6 سجلات + `tools/` + `templates/` · (ضمن SEAL-S0)
E13 · 2026-12-02T20:20Z · قياس · S0 · تشغيل `tools/gates.sh` في `--snapshot-only` + fuzz للـparser + إثبات فشل إيجابي مقصود · `out/logs/s0_*`
E14 · 2026-12-02T20:23Z · تسليم · S0 · `S0-OUTPUT.zip` — البصمة في رسالة التسليم · `MANIFEST-OUT`
E15 · 2026-12-02T20:24Z · قياس · S0 · fixtures إيجابية/سلبية لـcheck_manifest: 4/4 كما هو متوقع (exit 0/1/1/0) · `out/logs/s0_fixtures.log`
E16 · 2026-12-02T20:26Z · فحص · S0 · `gates.py` كامل على dhad-v2: overall PASS (G1,2,3,4,5,7,8,10؛ G6/G9 SKIP غير منطبق) · `out/gates.json`
E17 · 2026-12-02T20:27Z · قرار · S0 · تسجيل ENV-01 كاستثناء معلن وحيد في `tools/tier_a_exceptions.txt` (بيد المراجع) · `DECISIONS/D-04` (يُضاف)
E18 · 2026-12-02T20:31Z · تسليم · S0 · snapshot حتمي بايتيًّا (إعادة بناء متطابقة) · `sha256 18a1da5d…`
E19 · 2026-12-02T20:33Z · فحص · S0 · Tier A: 524 مطابق + ENV-01 مُعلن؛ verify/: 7/7 مطابق · `out/logs/s0_final_evidence.log`
