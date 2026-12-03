# CLAIMS — كل ادعاء برقمه ودليله
| # | الادعاء | النوع | الحالة | الدليل |
|---|---|---|---|---|
| C-001 | 27/27 اختبارًا أساسية ناجحة | آلي | مؤكد | `out/logs/s0_cargo-test-baseline.log` |
| C-002 | 566,280 ذرّة فضاء 0.5 و46,318 اختلافًا/3 فئات قبل التصحيح | آلي | مؤكد | `s0_oracle-v13-stage0-baseline.log` |
| C-003 | 0 اختلاف بعد C1/C2 على 566,280 | آلي | مؤكد | `s1_gate-evidence-nocapture.log` |
| C-004 | 144,967,680 ذرّة/0 اختلاف (prosody كامل) | آلي | مؤكد | `s1_oracle-v13-full-prosody-gate2.log` |
| C-005 | 12,472/12,472 تيارًا بالهاشين | آلي | مؤكد | `K1B_CORPUS core+phonetic 12472` |
| C-006 | 26/26 حالة + 5/5 مراسٍ | آلي | مؤكد | `K1B_CASES* 26/26` |
| C-007 | 16/16 ترتيب | آلي | مؤكد | `ORDER_CASES 16/16` |
| C-008 | طفرات 146: 141 قُتلت/3 مكافئة/2 غير صالحة | آلي | مؤكد | `s1_cargo-mutants-gate2[.rerun].log` + `out/mutants-gate2/missed.txt` |
| C-009 | fmt/clippy/test خضراء | آلي | مؤكد | `s1_gate-final-*.log` |
| C-010 | لا اختبار فعلي «نصّ → هاش» | — | **لم يُختبر** | لا خط نص في Rust |
| C-011 | `work/qd/.git/index` تغيّر بعد أداة الفحص | آلي | مؤكد (وقعت) / السبب غير محقَّق | `s1_bootstrap-check-after.log` + `MANIFEST.sha256` |
| C-012 | لا تعديل لي على أي ملف في `DHAD-BOOTSTRAP/` أو `verify/` | دستوري | مؤكد (بصمات تسليم S1) | `MANIFEST-OUT` 87 ملفًا |
