// StatusById - گزارش تحویل با شناسه پیام.
//
// شناسه‌ها رشته‌اند. دسته‌ای و با فاصله چند دقیقه بپرسید.
// شرط را روی statusCode بگذارید، نه شرح فارسی status.
//
// جز ureq به چیزی وابسته نیست؛ الگوی درخواست مانند نمونه‌های نسخه ۳ است.
//
//   PAYAM_RESAN_API_KEY=... cargo run --example v4-status-by-id

// docs:start
use std::error::Error;

fn main() -> Result<(), Box<dyn Error>> {
    let payload = ureq::json!({
        "apiKey": std::env::var("PAYAM_RESAN_API_KEY")?,
        "ids": ["516000000000000001", "516000000000000002"],
    });

    let response: ureq::serde_json::Value =
        ureq::post("https://www.payam-resan.com/uapi/v4/StatusById")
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

    // این پنج کد هنوز در جریان‌اند؛ چند دقیقه بعد دوباره استعلام کنید.
    const PENDING: [i64; 5] = [0, 1, 2, 3, 10];
    for message in response["result"].as_array().unwrap_or(&vec![]) {
        let code = message["statusCode"].as_i64().unwrap_or(-1);
        let again = if PENDING.contains(&code) {
            " (بعداً دوباره بپرسید)"
        } else {
            ""
        };
        println!(
            "{}: {}{}",
            message["id"],
            message["status"].as_str().unwrap_or(""),
            again
        );
        if let Some(reason) = message["rejectionReason"].as_str() {
            println!("دلیل رد: {}", reason);
        }
    }

    Ok(())
}
// docs:end
