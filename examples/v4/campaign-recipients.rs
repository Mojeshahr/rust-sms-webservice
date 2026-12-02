// campaign/recipients - گیرندگان و وضعیت هر کدام.
//
// پس از recipientsSeeded برابر true در campaign/get این متد را اجرا کنید.
// وضعیت گیرنده کمپین با StatusById فرق دارد؛ null یعنی هنوز ارسال نشده است.
//
// جز ureq به چیزی وابسته نیست؛ الگوی درخواست مانند نمونه‌های نسخه ۳ است.
//
//   PAYAM_RESAN_API_KEY=... PAYAM_RESAN_CAMPAIGN_ID=... cargo run --example v4-campaign-recipients

// docs:start
use std::error::Error;

fn main() -> Result<(), Box<dyn Error>> {
    let payload = ureq::json!({
        "apiKey": std::env::var("PAYAM_RESAN_API_KEY")?,
        // از campaign/draft یا campaign/submit گرفته می‌شود.
        "campaignId": std::env::var("PAYAM_RESAN_CAMPAIGN_ID")?,
        "page": 1,
    });

    let response: ureq::serde_json::Value =
        ureq::post("https://www.payam-resan.com/uapi/v4/campaign/recipients")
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

    let page = &response["result"];
    println!(
        "صفحه {} از {}، کل: {}",
        page["page"], page["totalPages"], page["totalCount"]
    );
    for recipient in page["items"].as_array().unwrap_or(&vec![]) {
        let status = if recipient["status"].is_null() {
            "هنوز ارسال نشده".to_string()
        } else {
            recipient["status"].to_string()
        };
        println!(
            "{}: {} — {}، {} ریال",
            recipient["mobile"],
            status,
            recipient["statusTitle"].as_str().unwrap_or(""),
            recipient["reducedCredit"]
        );
        println!(
            "زمان ارسال: {}",
            recipient["sentAt"].as_str().unwrap_or("ثبت نشده")
        );
    }
    // برای صفحه بعد page را زیاد کنید؛ از totalPages جلوتر نروید.

    Ok(())
}
// docs:end
