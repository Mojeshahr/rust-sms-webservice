// phonebook/group - ساخت گروه دفترچه تلفن.
//
// نام گروه الزامی است. groupId پاسخ را برای متدهای مخاطبان نگه دارید.
// ساخت گروه چیزی ارسال نمی‌کند؛ کلید باید مجوز Phonebook داشته باشد.
//
// جز ureq به چیزی وابسته نیست؛ الگوی درخواست مانند نمونه‌های نسخه ۳ است.
//
//   PAYAM_RESAN_API_KEY=... cargo run --example v4-phonebook-group

// docs:start
use std::error::Error;

fn main() -> Result<(), Box<dyn Error>> {
    let payload = ureq::json!({
        "apiKey": std::env::var("PAYAM_RESAN_API_KEY")?,
        "name": "مشتریان نمونه",
        "note": "نمونه اتصال Rust",
        "iconKey": null,
    });

    let response: ureq::serde_json::Value =
        ureq::post("https://www.payam-resan.com/uapi/v4/phonebook/group")
            .set("source-app", "fsc-rust")
            .send_json(payload)?
            .into_json()?;

    if response["success"] != true {
        if !response["moreInfo"].is_null() {
            eprintln!("جزئیات: {}", response["moreInfo"]);
        }
        eprintln!(
            "ناموفق. کد {}: {}",
            response["errorCode"], response["error"]
        );
        std::process::exit(1);
    }

    println!("شناسه گروه: {}", response["result"]["groupId"]);

    Ok(())
}
// docs:end
