<div align="center">

<a href="https://payam-resan.com">
  <img src=".github/assets/logo.svg" width="64" height="64" alt="پیام رسان">
</a>

<h1>نمونه‌کدهای Rust وب‌سرویس پیام رسان</h1>

اتصال به وب‌سرویس <a href="https://payam-resan.com"><b>پنل پیامکی پیام رسان</b></a> با Rust<br>
یک فایل قابل اجرا به‌ازای هر متد سرویس

[![API](https://img.shields.io/badge/API-V3%20%7C%20V4-0a7cbd)](https://payam-resan.com)
[![Rust](https://img.shields.io/badge/Rust-2021-dea584)](https://www.rust-lang.org)
[![Dependency](https://img.shields.io/badge/dependency-ureq-2ea44f)](https://crates.io/crates/ureq)
[![License](https://img.shields.io/badge/license-MIT-6e7781)](LICENSE)

<b>فارسی</b> · <a href="README.en.md">English</a>

</div>

<sub>دنبال زبان دیگری هستید؟ همین نمونه‌ها برای زبان‌های دیگر هم در
[github.com/Mojeshahr](https://github.com/Mojeshahr) هست.</sub>

---

## شروع سریع

```bash
git clone https://github.com/Mojeshahr/rust-sms-webservice.git
cd rust-sms-webservice

export PAYAM_RESAN_API_KEY='123456-XXXXXXXXXXXXXXX'
export PAYAM_RESAN_SENDER='30004040'

cargo run --example account-info
```

با `account-info` شروع کنید: چیزی ارسال نمی‌کند، اعتباری مصرف نمی‌کند، و اگر
جواب داد یعنی کلید و اتصال هر دو سالم‌اند.

## چرا یک وابستگی

زبان Rust نه کلاینت HTTP در کتابخانه استانداردش دارد و نه JSON، پس برخلاف نمونه‌های
PHP و Python و Node و C# نمی‌شود صفر وابستگی داشت. یکی دارد.

کتابخانه `ureq` با ویژگی `json` هر دو را می‌دهد، چون خودش `serde_json` را دوباره صادر
می‌کند: `ureq::json!` بدنه را می‌سازد و `ureq::serde_json::Value` پاسخ را
می‌خواند.

عمداً blocking است. `reqwest` یک async runtime با خودش می‌آورد، و نمونه‌ای که با
`#[tokio::main]` شروع شود اول runtime را یاد می‌دهد نه API را.

## پیش از ارسال واقعی

یک سرور آزمایشی هست که مثل سرور عملیاتی جواب می‌دهد ولی پیامکی نمی‌فرستد و
اعتباری مصرف نمی‌کند. کافی است `V3` در نشانی را با `V3SandBox` عوض کنید.
متد `TokenList` در آن محیط قالب‌های ساختگی برمی‌گرداند؛ برای قالب‌های واقعی
حساب از سرور عملیاتی استفاده کنید. موفقیت در sandbox اعتبار کلید واقعی را ثابت نمی‌کند.

برای V4، نشانی پایه `https://www.payam-resan.com/uapi/v4` را با
`https://www.payam-resan.com/uapi/v4/sandbox` جایگزین کنید. متد `SendMultiple`
در sandbox نسخه ۴ ارائه نمی‌شود.

## متدهای V3

<div dir="rtl">

| نمونه | متد | کار |
|---|---|---|
| [account-info.rs](examples/v3/account-info.rs) | `AccountInfo` | اعتبار و خطوط فعال |
| [send.rs](examples/v3/send.rs) | `Send` | ارسال ساده با `GET` |
| [send-bulk.rs](examples/v3/send-bulk.rs) | `SendBulk` | یک متن به چند گیرنده، با شناسه پی‌گیری |
| [send-multiple.rs](examples/v3/send-multiple.rs) | `SendMultiple` | متن جدا برای هر گیرنده |
| [token-list.rs](examples/v3/token-list.rs) | `TokenList` | فهرست قالب‌ها |
| [send-token-single.rs](examples/v3/send-token-single.rs) | `SendTokenSingle` | ارسال قالب به یک شماره |
| [send-token-single-get.rs](examples/v3/send-token-single-get.rs) | `SendTokenSingle` | همان، با `GET` |
| [send-token-single-concat-param.rs](examples/v3/send-token-single-concat-param.rs) | `SendTokenSingleConcatParam` | مقادیر قالب در رشته `p` با جداکننده نقطه‌ویرگول |
| [send-token-single-concat-param-get.rs](examples/v3/send-token-single-concat-param-get.rs) | `SendTokenSingleConcatParam` | همان، با `GET` |
| [send-token-multi.rs](examples/v3/send-token-multi.rs) | `SendTokenMulti` | یک قالب، چند گیرنده |
| [status-by-id.rs](examples/v3/status-by-id.rs) | `StatusById` | وضعیت با شناسه سامانه |
| [status-by-user-trace-id.rs](examples/v3/status-by-user-trace-id.rs) | `StatusByUserTraceId` | وضعیت با شناسه خودتان |
| [get-inbox.rs](examples/v3/get-inbox.rs) | `GetInbox` | پیامک‌های رسیده |

</div>

هر کدام با `cargo run --example <نام>` اجرا می‌شوند، بدون پسوند.

## متدهای V4

نسخه ۴ همان الگوی blocking با `ureq` و همان یک وابستگی را نگه می‌دارد.
نام نمونه‌های Cargo پیشوند `v4-` دارد:

```bash
cargo run --example v4-get-account-info
```

با همین استعلام حساب شروع کنید؛ چیزی ارسال نمی‌کند. نام فیلدهای JSON در V4
شامل `apiKey`، `success`، `errorCode`، `error`، `moreInfo` و `result` است.
شناسه پیام و پی‌گیری رشته‌اند؛ شماره تلفن همچنان `i64` است. مبلغ‌ها به ریال‌اند.
پارامترهای قالب در GET با `P1` تا `P10` یا `P` و در JSON با `p1` تا `p10`
یا `p` فرستاده می‌شوند.

<div dir="rtl">

| نمونه | متد | کار |
|---|---|---|
| [get-account-info.rs](examples/v4/get-account-info.rs) | `GetAccountInfo` | اعتبار و خطوط مجاز کلید |
| [send.rs](examples/v4/send.rs) | `Send` | یک متن به چند گیرنده با `POST` |
| [send-bulk.rs](examples/v4/send-bulk.rs) | `SendBulk` | یک متن با شناسه پی‌گیری و زمان‌بندی اختیاری |
| [send-multiple.rs](examples/v4/send-multiple.rs) | `SendMultiple` | متن و فرستنده جدا برای هر گیرنده |
| [get-token.rs](examples/v4/get-token.rs) | `GetToken` | فهرست قالب‌ها و وضعیت تأیید |
| [send-token-single.rs](examples/v4/send-token-single.rs) | `SendTokenSingle` | ارسال قالب به یک شماره |
| [send-token-single-get.rs](examples/v4/send-token-single-get.rs) | `SendTokenSingle` | همان، با `GET` |
| [send-token-single-concat-param.rs](examples/v4/send-token-single-concat-param.rs) | `SendTokenSingleConcatParam` | پارامترهای قالب با جداکننده نقطه‌ویرگول |
| [send-token-single-concat-param-get.rs](examples/v4/send-token-single-concat-param-get.rs) | `SendTokenSingleConcatParam` | همان، با `GET` |
| [send-token-multi.rs](examples/v4/send-token-multi.rs) | `SendTokenMulti` | ارسال قالب به چند گیرنده با شناسه پی‌گیری |
| [send-otp.rs](examples/v4/send-otp.rs) | `SendOtp` | ارسال کد بدون قالب اختصاصی |
| [send-voice-otp.rs](examples/v4/send-voice-otp.rs) | `SendVoiceOtp` | خواندن کد با تماس صوتی |
| [status-by-id.rs](examples/v4/status-by-id.rs) | `StatusById` | گزارش تحویل با شناسه پیام |
| [status-by-user-trace-id.rs](examples/v4/status-by-user-trace-id.rs) | `StatusByUserTraceId` | گزارش تحویل با شناسه خودتان |
| [get-inbox.rs](examples/v4/get-inbox.rs) | `GetInbox` | پیام‌های ورودی خوانده‌نشده؛ بلافاصله ذخیره کنید |
| [phonebook-groups.rs](examples/v4/phonebook-groups.rs) | `phonebook/groups` | فهرست گروه‌های دفترچه تلفن |
| [phonebook-group.rs](examples/v4/phonebook-group.rs) | `phonebook/group` | ساخت گروه |
| [phonebook-group-with-contacts.rs](examples/v4/phonebook-group-with-contacts.rs) | `phonebook/group-with-contacts` | ساخت گروه همراه مخاطبان |
| [phonebook-contacts.rs](examples/v4/phonebook-contacts.rs) | `phonebook/contacts` | افزودن یا ویرایش مخاطبان |
| [phonebook-contacts-remove.rs](examples/v4/phonebook-contacts-remove.rs) | `phonebook/contacts/remove` | حذف مخاطبان از گروه |
| [campaign-draft.rs](examples/v4/campaign-draft.rs) | `campaign/draft` | پیش‌نویس و برآورد هزینه، بدون ارسال |
| [campaign-draft-finalize.rs](examples/v4/campaign-draft-finalize.rs) | `campaign/draft/finalize` | نهایی‌سازی پیش‌نویس برای ارسال |
| [campaign-submit.rs](examples/v4/campaign-submit.rs) | `campaign/submit` | ساخت و نهایی‌سازی در یک درخواست |
| [campaign-get.rs](examples/v4/campaign-get.rs) | `campaign/get` | پیشرفت و هزینه خالص کمپین |
| [campaign-search.rs](examples/v4/campaign-search.rs) | `campaign/search` | جست‌وجو و صفحه‌بندی کمپین‌ها |
| [campaign-recipients.rs](examples/v4/campaign-recipients.rs) | `campaign/recipients` | صفحه‌بندی گیرندگان و وضعیت آن‌ها |

</div>

نمونه‌های قالب، `PAYAM_RESAN_TEMPLATE_KEY` را می‌خوانند و پیش‌فرضشان `verifycode`
است؛ کلید قالب تأییدشده حساب خودتان را بگذارید. ویرایش و حذف مخاطبان به
`PAYAM_RESAN_GROUP_ID` و استعلام کمپین و نهایی‌سازی پیش‌نویس به
`PAYAM_RESAN_CAMPAIGN_ID` نیاز دارند. شناسه‌ها را از پاسخ ساخت یا فهرست بگیرید.
نمونه متغیرها در [.env.example](.env.example) است.

زمان‌بندی بر مبنای وقت محلی تهران با قالب `YYYY-MM-DDTHH:mm:ss` و بدون `Z`
یا offset است؛ `sendTime: null` یعنی ارسال فوری. فهرست گیرندگان کمپین پس از
`recipientsSeeded: true` آماده است و شماره صفحه از ۱ شروع می‌شود.

## استفاده در پروژه خودتان

نمونه‌ها به هیچ چیز این مخزن وابسته نیستند، پس کپی‌کردن بدنه `main` داخل کد
خودتان کافی است. وابستگی را این‌طور اضافه کنید:

```toml
[dependencies]
ureq = { version = "2", features = ["json"] }
```

اگر پروژه‌تان async است و `reqwest` دارد، فقط لایه ارسال را عوض کنید؛ شکل
درخواست و بررسی پاسخ همان است.

همه نمونه‌ها هدر `source-app: fsc-rust` را برای ثبت نام این مخزن در گزارش
درخواست‌ها می‌فرستند. کلید API همچنان در بدنه یا query خود متد قرار می‌گیرد.

## چند نکته برای V3 که وقت‌تان را می‌خرد

**کد وضعیت HTTP و فیلد موفقیت را بررسی کنید.** همه عملیات V3 و V4 پاسخ‌های
`200`، `429` و `default` را مستند کرده‌اند؛ پاسخ غیر ۲xx ممکن است پاکت معمول
را نداشته باشد. حتی با HTTP `200`، در V3 فیلد `Success` و در V4 فیلد `success`
را بررسی کنید.

**کتابخانه `ureq` وضعیت غیر ۲xx را خودش خطا حساب می‌کند.** یعنی نشانی اشتباه به‌جای
رسیدن به بررسی `Success`، یک خطای گویا با کد وضعیت می‌دهد. هر دو مسیر به پیام
خوانا می‌رسند.

**شماره گیرنده صفر ابتدایی ندارد.** یعنی `9121112222` یا با کد کشور
`989121112222`. شماره‌ای که با `9` یا `989` شروع نشود کد خطای `13` می‌گیرد.

**متن را دوباره encode نکنید.** در `send.rs` متد `query` خودش یک بار این کار را
می‌کند. اگر پیش از آن هم encode کنید، پیامک با نویسه‌های `%D8` به گوشی می‌رسد.

**برای هر گیرنده یک `UserTraceId` یکتا بفرستید.** بعد از یک timeout، این تنها
راه فهمیدن این است که پیامک ثبت شده یا نه.

## امنیت کلید

کلید یک راز است. در مخزن کد، در جاوااسکریپت مرورگر و در بسته اپلیکیشن موبایل
نباید قرار بگیرد. جای آن متغیر محیطی است، همان‌طور که همه نمونه‌ها می‌خوانندش.

اگر کلیدی لو رفت، از پنل یکی تازه بسازید. کلید حذف‌شده برنمی‌گردد.

## ساختار

<div dir="rtl">

| مسیر | چه چیزی دارد |
|---|---|
| `Cargo.toml` | تنها وابستگی، و یک بلوک `[[example]]` به‌ازای هر متد |
| `examples/v3/` | یک نمونه مستقل به‌ازای هر عملیات سرویس |
| `examples/v4/` | نمونه‌های V4 با نام Cargo به شکل `v4-<نام>` |
| `.env.example` | نمونه متغیرهای محیطی |

</div>

عدد `v3` در مسیر عمدی است. نسخه تازه سرویس یعنی پوشه `examples/v<n>/` تازه، و
پوشه موجود دست‌نخورده می‌ماند.

## مستندات و پشتیبانی

راهنمای کامل وب‌سرویس در [docs.payam-resan.com](https://docs.payam-resan.com)
است. توصیف ماشین‌خوان OpenAPI هم در
[sms-webservice-spec](https://github.com/Mojeshahr/sms-webservice-spec).

سؤال یا خطایی هست؟ [issue باز کنید](https://github.com/Mojeshahr/rust-sms-webservice/issues)
یا با [پشتیبانی](https://payam-resan.com) تماس بگیرید.

## مجوز

منتشرشده با مجوز MIT. متن کامل در [`LICENSE`](LICENSE).

<br>
<div align="center">
  <sub>
    <img src=".github/assets/logo.svg" width="16" height="16" alt="" align="top">
    &nbsp;<b>پنل پیامکی پیام رسان - موج شهر</b>&nbsp;
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset=".github/assets/mojeshahr-dark.svg">
      <img src=".github/assets/mojeshahr-light.svg" width="16" height="16" alt="" align="top">
    </picture>
  </sub>
  <br>
  <sub>
    <a href="https://payam-resan.com">payam-resan.com</a>
    &nbsp;·&nbsp;
    <a href="https://mojeshahr.ir">mojeshahr.ir</a>
  </sub>
</div>
