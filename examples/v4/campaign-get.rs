// campaign/get - پیشرفت و هزینه خالص کمپین.
//
// reducedCredit مبلغ کسرشده منهای مبلغ برگشتی و به ریال است.
// فهرست گیرندگان فقط پس از recipientsSeeded برابر true آماده دریافت است.
//
// جز ureq به چیزی وابسته نیست؛ الگوی درخواست مانند نمونه‌های نسخه ۳ است.
//
//   PAYAM_RESAN_API_KEY=... PAYAM_RESAN_CAMPAIGN_ID=... cargo run --example v4-campaign-get

// docs:start
use std::error::Error;

fn main() -> Result<(), Box<dyn Error>> {
    let payload = ureq::json!({
        "apiKey": std::env::var("PAYAM_RESAN_API_KEY")?,
        "campaignId": std::env::var("PAYAM_RESAN_CAMPAIGN_ID")?,
    });

    let response: ureq::serde_json::Value =
        ureq::post("https://www.payam-resan.com/uapi/v4/campaign/get")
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
    println!(
        "کمپین: {}، {}",
        campaign["campaignId"],
        campaign["title"].as_str().unwrap_or("")
    );
    println!(
        "وضعیت: {} — {}",
        campaign["status"],
        campaign["statusTitle"].as_str().unwrap_or("")
    );
    println!(
        "پیشرفت: {} از {} ({}٪)",
        campaign["processed"], campaign["total"], campaign["percent"]
    );
    println!("هزینه خالص: {} ریال", campaign["reducedCredit"]);
    println!("گیرندگان آماده‌اند: {}", campaign["recipientsSeeded"]);
    for count in campaign["statusCounts"].as_array().unwrap_or(&vec![]) {
        // این کد از جدول وضعیت گیرندگان کمپین است، نه جدول StatusById.
        println!(
            "{}: {} — {}",
            count["status"],
            count["title"].as_str().unwrap_or(""),
            count["count"]
        );
    }

    Ok(())
}
// docs:end
