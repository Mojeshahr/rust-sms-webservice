// phonebook/groups - گروه‌های دفترچه تلفن.
//
// شناسه هر گروه برای افزودن و حذف مخاطب یا ارسال کمپین به کار می‌رود.
// کلید باید مجوز Phonebook داشته باشد.
//
// جز ureq به چیزی وابسته نیست؛ الگوی درخواست مانند نمونه‌های نسخه ۳ است.
//
//   PAYAM_RESAN_API_KEY=... cargo run --example v4-phonebook-groups

// docs:start
use std::error::Error;

fn main() -> Result<(), Box<dyn Error>> {
    let payload = ureq::json!({
        "apiKey": std::env::var("PAYAM_RESAN_API_KEY")?,
    });

    let response: ureq::serde_json::Value =
        ureq::post("https://www.payam-resan.com/uapi/v4/phonebook/groups")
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

    for group in response["result"].as_array().unwrap_or(&vec![]) {
        let count = if group["contactCount"].is_null() {
            "نامشخص".to_string()
        } else {
            group["contactCount"].to_string()
        };
        println!(
            "{}: {}، تعداد: {}",
            group["id"],
            group["name"].as_str().unwrap_or(""),
            count
        );
    }

    Ok(())
}
// docs:end
