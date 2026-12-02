// campaign/submit - ساخت و نهایی‌سازی در یک درخواست.
//
// این متد ارسال را نهایی می‌کند و در صورت خطا پیش‌نویس ساخته‌شده را حذف می‌کند.
// اگر اول برآورد هزینه می‌خواهید، campaign/draft را بردارید.
//
// جز ureq به چیزی وابسته نیست؛ الگوی درخواست مانند نمونه‌های نسخه ۳ است.
//
//   PAYAM_RESAN_API_KEY=... PAYAM_RESAN_SENDER=... cargo run --example v4-campaign-submit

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
        ureq::post("https://www.payam-resan.com/uapi/v4/campaign/submit")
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
        "وضعیت: {} — {}",
        campaign["status"],
        campaign["statusTitle"].as_str().unwrap_or("")
    );
    println!(
        "زمان ارسال: {}",
        campaign["scheduledAt"].as_str().unwrap_or("فوری")
    );

    Ok(())
}
// docs:end
