// campaign/draft - ساخت پیش‌نویس و برآورد هزینه.
//
// این متد چیزی ارسال نمی‌کند؛ برای ارسال باید پیش‌نویس را نهایی کنید.
// canAfford و readyToSubmit و issues را پیش از نهایی‌سازی بررسی کنید.
//
// جز ureq به چیزی وابسته نیست؛ الگوی درخواست مانند نمونه‌های نسخه ۳ است.
//
//   PAYAM_RESAN_API_KEY=... PAYAM_RESAN_SENDER=... cargo run --example v4-campaign-draft

// docs:start
use std::error::Error;

fn main() -> Result<(), Box<dyn Error>> {
    let sender: i64 = std::env::var("PAYAM_RESAN_SENDER")?.parse()?;

    let payload = ureq::json!({
        "apiKey": std::env::var("PAYAM_RESAN_API_KEY")?,
        "title": "کمپین نمونه",
        "note": "نمونه اتصال Rust",
        "sender": sender,
        "text": "سفارش شما ثبت شد.",
        // وقت محلی تهران بدون Z یا offset؛ null یعنی ارسال فوری.
        "sendTime": null,
        "recipients": [9121112222i64],
        "phoneBookGroupIds": [],
    });

    let response: ureq::serde_json::Value =
        ureq::post("https://www.payam-resan.com/uapi/v4/campaign/draft")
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

    let campaign = &response["result"];
    println!("کمپین: {}", campaign["campaignId"]);
    println!(
        "گیرندگان: {}، حذف‌شده: {}",
        campaign["totalRecipients"], campaign["excludedCount"]
    );
    println!(
        "اعتبار لازم: {}، اعتبار فعلی: {} ریال",
        campaign["requiredCredit"], campaign["currentCredit"]
    );
    println!("اعتبار کافی: {}", campaign["canAfford"]);
    println!("آماده ثبت: {}", campaign["readyToSubmit"]);
    for issue in campaign["issues"].as_array().unwrap_or(&vec![]) {
        println!("نیاز به بررسی: {}", issue.as_str().unwrap_or(""));
    }

    Ok(())
}
// docs:end
