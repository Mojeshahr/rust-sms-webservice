// campaign/search - جست‌وجوی کمپین‌های API.
//
// از جدید به قدیم، با فیلتر عنوان، یادداشت، وضعیت یا زمان ایجاد جست‌وجو کنید.
// صفحه‌بندی از ۱ شروع می‌شود؛ اندازه صفحه را سرور تعیین می‌کند.
//
// جز ureq به چیزی وابسته نیست؛ الگوی درخواست مانند نمونه‌های نسخه ۳ است.
//
//   PAYAM_RESAN_API_KEY=... cargo run --example v4-campaign-search

// docs:start
use std::error::Error;

fn main() -> Result<(), Box<dyn Error>> {
    let payload = ureq::json!({
        "apiKey": std::env::var("PAYAM_RESAN_API_KEY")?,
        "titleContains": null,
        "noteContains": null,
        // null یعنی همه؛ ۱ در جریان، ۲ نیازمند بررسی، ۳ پایان‌یافته.
        "state": null,
        // وقت تهران با قالب YYYY-MM-DDTHH:mm:ss، بدون Z یا offset.
        "createdFrom": null,
        "createdTo": null,
        "page": 1,
    });

    let response: ureq::serde_json::Value =
        ureq::post("https://www.payam-resan.com/uapi/v4/campaign/search")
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
    for campaign in page["items"].as_array().unwrap_or(&vec![]) {
        println!(
            "{}: {} — {}",
            campaign["campaignId"],
            campaign["title"].as_str().unwrap_or(""),
            campaign["statusTitle"].as_str().unwrap_or("")
        );
    }
    // برای صفحه بعد page را زیاد کنید؛ از totalPages جلوتر نروید.

    Ok(())
}
// docs:end
