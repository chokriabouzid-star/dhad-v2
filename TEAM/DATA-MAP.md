# خريطة الملفات — للمراجع والمستشار
> اقرأ هذا الملف أولًا. كل رابط هنا يعمل مباشرة بعد جعل المستودع عامًّا.

## 1) ابدأ من هنا
| الملف | لماذا تقرأه |
|---|---|
| [09-OPERATING-SYSTEM.md](https://raw.githubusercontent.com/chokriabouzid-star/dhad-v2/main/09-OPERATING-SYSTEM.md) | المنهجية المتفق عليها — قواعد العمل |
| [STATE.md](https://raw.githubusercontent.com/chokriabouzid-star/dhad-v2/main/STATE.md) | أين وصل المشروع الآن |
| [TEAM/ASSIGNMENT-R1.md](https://raw.githubusercontent.com/chokriabouzid-star/dhad-v2/main/TEAM/ASSIGNMENT-R1.md) | مهمتك الحالية (المراجع) |
| [TEAM/ASSIGNMENT-CONSULTANT-R1.md](https://raw.githubusercontent.com/chokriabouzid-star/dhad-v2/main/TEAM/ASSIGNMENT-CONSULTANT-R1.md) | مهمتك الحالية (المستشار) |

## 2) الكود — للمراجعين التقنيين
| الملف | ما فيه |
|---|---|
| [crate/src/validate.rs](https://raw.githubusercontent.com/chokriabouzid-star/dhad-v2/main/crate/src/validate.rs) | قواعد التحقق كلها (I01–I26) + ترتيب الفحص |
| [crate/src/hash.rs](https://raw.githubusercontent.com/chokriabouzid-star/dhad-v2/main/crate/src/hash.rs) | CoreHash V2 و PhoneticHash V2 |
| [crate/src/error.rs](https://raw.githubusercontent.com/chokriabouzid-star/dhad-v2/main/crate/src/error.rs) | أسماء الأخطاء |
| [crate/src/registry.rs](https://raw.githubusercontent.com/chokriabouzid-star/dhad-v2/main/crate/src/registry.rs) | سجل الحروف (Base IDs) |
| [crate/src/atom.rs](https://raw.githubusercontent.com/chokriabouzid-star/dhad-v2/main/crate/src/atom.rs) | بناء الوحدة 8 بايت |
| [vendor/dhad-src/src/invariants.rs](https://raw.githubusercontent.com/chokriabouzid-star/dhad-v2/main/vendor/dhad-src/src/invariants.rs) | **المرجع المستقل v1.3** — يُقارَن به |

## 3) الاختبارات — للتحقق من التغطية
| الملف | نوع الاختبار |
|---|---|
| [crate/tests/prosody.rs](https://raw.githubusercontent.com/chokriabouzid-star/dhad-v2/main/crate/tests/prosody.rs) | كل قاعدة إيقاع مرفوضة باسمها |
| [crate/tests/properties.rs](https://raw.githubusercontent.com/chokriabouzid-star/dhad-v2/main/crate/tests/properties.rs) | فصل البصمتين عن بعضهما |
| [crate/tests/order_cases.rs](https://raw.githubusercontent.com/chokriabouzid-star/dhad-v2/main/crate/tests/order_cases.rs) | ترتيب الأخطاء (16 حالة) |
| [crate/tests/no_panic.rs](https://raw.githubusercontent.com/chokriabouzid-star/dhad-v2/main/crate/tests/no_panic.rs) | لا انفجار + تحقق مستقل |
| [crate/tests/oracle_v13.rs](https://raw.githubusercontent.com/chokriabouzid-star/dhad-v2/main/crate/tests/oracle_v13.rs) | مقارنة مع v1.3 على 145 مليون تركيبة |

## 4) الأدلة والأرقام
| الملف | ما يثبته |
|---|---|
| [out/s1/s1_REPORT.md](https://raw.githubusercontent.com/chokriabouzid-star/dhad-v2/main/out/s1/s1_REPORT.md) | تقرير الجلسة السابقة |
| [out/s1/s1_HANDOFF.md](https://raw.githubusercontent.com/chokriabouzid-star/dhad-v2/main/out/s1/s1_HANDOFF.md) | ملاحظات التسليم |
| [CLAIMS.md](https://raw.githubusercontent.com/chokriabouzid-star/dhad-v2/main/CLAIMS.md) | كل ادعاء ودليله |
| [DELTAS.md](https://raw.githubusercontent.com/chokriabouzid-star/dhad-v2/main/DELTAS.md) | الانحرافات المعلنة |

## 5) ما **لا** تستطيع قراءته (وهذا مقصود)
- `verify/full/*.xz` — أرشيف مضغوط كبير؛ الأرقام المقفلة الموجودة في البطاقات هي المرجع.
- `crate/target/` — مخرجات بناء، لا قيمة لها.

## قاعدة العمل
- اقرأ **الأرقام** من البطاقات، والـ**سلوك** من الكود، والـ**أدلة** من السجلات.
- إن تعارض الاثنان: هذا **بالضبط** ما تبحث عنه — أبلغ عنه.
