# إسناد المهمة R1 — مراجعة تسليم S1

## أنت
**المراجع.** وكيل Arena Agent بطرفية. تشغّل كل شيء بنفسك.

## ممنوع
لا `git push`، لا فتح طلب دمج، **لا تصلح أي كود**. تقرأ، تشغّل، تحكم، وتُخرج ملفًا نصيًّا.

## جهّز بيئتك أولًا
```bash
git clone https://github.com/chokriabouzid-star/dhad-v2.git
cd dhad-v2
bash tools/unpack-verify.sh
cd crate && DHAD_VERIFY_DIR=../verify cargo test --release
```

## المطلوب: تحقّق فعلي، لا قراءة فقط
شغّل هذه وسجّل مخرجاتها في تقريرك:

| # | الأمر | المتوقع |
|---|---|---|
| 1 | `cargo test --release` | **49 ناجح، 0 فشل** |
| 2 | `cargo test --release -- --ignored --nocapture` | `ORACLE mode=prosody-0..255 total=144967680 diffs=0` |
| 3 | `cargo test --release --test verify_corpus -- --nocapture` | `K1B_CORPUS ... 12472/12472` |
| 4 | `cargo clippy --all-targets -- -D warnings` | صفر تحذيرات |
| 5 | `cargo fmt --check` | صفر |

ثم اقرأ:
- `crate/src/validate.rs` — ترتيب الفحص I01–I26
- `crate/src/hash.rs` — الصيغتان
- `vendor/dhad-src/src/invariants.rs` — المرجع المستقل v1.3
- `out/s1/s1_REPORT.md` — تقرير المنفّذ السابق
- `DELTAS.md` — الانحرافات المعلنة (**D-07، D-08، N-01 تحتاج حكمك**)

## مخرَجك: `REVIEW-R1.md`
```markdown
# REVIEW-R1
## 1) ما شغّلته وما رأيته
| الأمر | الخرج كما ظهر حرفيًّا |
## 2) هل أرقامي تطابق المقفل؟
## 3) قراءة كود: هل ترتيب الفحص مطابق للقواعد؟ (اذكر رقم السطر)
## 4) الانحرافات D-07/D-08/N-01: موقفك
## 5) أخطاء أو مخاطر (بالدليل)
## 6) حكمك النهائي
- [ ] مقبول — افتح المرحلة التالية
- [ ] مقبول بشرط: <ثلاثة شروط كحد أقصى>
- [ ] مرفوض: <السبب>
```

انسخ محتوى الملف كاملًا في ردك — المالك سينقله إليّ.

---

## إضافي إلزامي (D-06/D-07 — أُضيف 2026-12-03 بعد R1)

### فحص سادس: G7 حتمية — **منفردًا، لا بالتوازي**
```bash
python3 tools/determinism.py crate verify
# المتوقع: STABLE: all 10 runs identical after timing normalization
```
⚠️ شغّله **وحده**. عند التزامنه مع أمر آخر ظهر `DRIFT` (تجربة المستشار) — وهذا يعطي نتيجة كاذبة.

### فحص سابع: بصمة قائمة الاختبارات (لا العدد وحده)
```bash
cd crate && cargo test --release -- --list 2>/dev/null | grep ': test$' | sort | sha256sum
```
سجّل البصمة الناتجة في تقريرك. العدد وحده (49) لا يقفل *أي* اختبارات نجحت.
