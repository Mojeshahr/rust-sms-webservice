// campaign/draft/finalize - نهایی‌سازی پیش‌نویس.
//
// این متد ارسال را نهایی می‌کند؛ برخلاف submit، خطا پیش‌نویس را حذف نمی‌کند.
// campaignId را از پاسخ ساخت پیش‌نویس بگیرید و ابتدا هزینه و issues را بررسی کنید.
//
// جز ureq به چیزی وابسته نیست؛ الگوی درخواست مانند نمونه‌های نسخه ۳ است.
//
//   PAYAM_RESAN_API_KEY=... PAYAM_RESAN_CAMPAIGN_ID=... cargo run --example v4-campaign-draft-finalize

// docs:start
use std::error::Error;

fn main() -> Result<(), Box<dyn Error>> {
    let payload = ureq::json!({
        "apiKey": std::env::var("PAYAM_RESAN_API_KEY")?,
        "campaignId": std::env::var("PAYAM_RESAN_CAMPAIGN_ID")?,
    });

    let response: ureq::serde_json::Value =
        ureq::post("https://www.payam-resan.com/uapi/v4/campaign/draft/finalize")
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
    // null در نهایی‌سازی لزوماً زمان ارسال را مشخص نمی‌کند؛ وضعیت را هم بخوانید.
    println!(
        "زمان ارسال: {}",
        campaign["scheduledAt"]
            .as_str()
            .unwrap_or("در پاسخ مشخص نشده")
    );

    Ok(())
}
// docs:end
