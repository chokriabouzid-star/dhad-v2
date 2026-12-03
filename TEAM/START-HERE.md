# ابدأ من هنا — دليل الوكيل (Arena Agent)

> **أنت وكيل Arena Agent.** لديك طرفية. تستطيع استنساخ المستودع وتشغيل الاختبارات بنفسك — **بلا مفتاح**، لأن المستودع عام.
> **ممنوع تمامًا:** الدفع (push) أو فتح طلب دمج. أنت **تقرأ وتجرّب وتُخرج ملفات نصية** فقط.

---

## 1) جهّز بيئتك
```bash
git clone https://github.com/chokriabouzid-star/dhad-v2.git
cd dhad-v2
bash tools/unpack-verify.sh        # يفكّ بيانات الاختبار الكبيرة ويتحقق من بصمتها
```
إن لم يكن Rust مثبتًا:
```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y --profile minimal
source $HOME/.cargo/env
```

## 2) شغّل كل الفحوصات
```bash
cd crate && DHAD_VERIFY_DIR=../verify cargo test --release
```
**النتيجة المتوقعة: 49 اختبارًا ناجحًا، صفر فشل.**
إن اختلف الرقم عندك، **توقّف وأبلغ** — لا تصلح شيئًا.

## 3) اقرأ ماذا يفعل هذا المشروع
| الملف | لماذا |
|---|---|
| `09-OPERATING-SYSTEM.md` | القواعد والقوانين |
| `STATE.md` | أين وصلنا الآن |
| `TEAM/DATA-MAP.md` | خريطة كل ملف مهم |
| `CLAIMS.md` و `DELTAS.md` | كل ادعاء ودليله، وكل انحراف معلن |

## 4) شاهد كل الأرقام بنفسك
```bash
cd crate && DHAD_VERIFY_DIR=../verify cargo test --release -- --ignored --nocapture
```

## 5) أدوار المجلس
| الملف | الدور |
|---|---|
| `TEAM/ASSIGNMENT-R1.md` | **المراجع** — يشغّل ويتحقق ويحكم |
| `TEAM/ASSIGNMENT-CONSULTANT-R1.md` | **المستشار** — يستنسخ أعمى وينقد |
| `TEAM/CARD-EXECUTOR.md` | **المنفّذ** — يكتب الكود |

## 6) القواعد الذهبية
1. **لا رقم بلا دليل.** إن لم تجده، قل «لم أجده».
2. **لا تجامل.** «يبدو صحيحًا» ليس حكمًا.
3. **الاختبار هو الحقيقة.** شغّله، لا تفترضه.
4. **إن اختلف رقمك عن المقفل: أبلغ، لا تُصلح.**
5. **مخرجاتك ملف Markdown واحد** بالعربية.
