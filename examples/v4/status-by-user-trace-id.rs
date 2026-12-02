// StatusByUserTraceId - گزارش تحویل با شناسه خودتان.
//
// پس از timeout، پیش از ارسال دوباره، ثبت شدن پیام را اینجا بررسی کنید.
// کد ۸ یعنی شناسه یافت نشد؛ ۰، ۱، ۲، ۳ و ۱۰ را بعداً دوباره استعلام کنید.
//
// جز ureq به چیزی وابسته نیست؛ الگوی درخواست مانند نمونه‌های نسخه ۳ است.
//
//   PAYAM_RESAN_API_KEY=... cargo run --example v4-status-by-user-trace-id

// docs:start
use std::error::Error;

fn main() -> Result<(), Box<dyn Error>> {
    let payload = ureq::json!({
        "apiKey": std::env::var("PAYAM_RESAN_API_KEY")?,
        "userTraceIds": ["1001", "1002"],
    });

    let response: ureq::serde_json::Value =
        ureq::post("https://www.payam-resan.com/uapi/v4/StatusByUserTraceId")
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
        // کد ۸ یعنی شناسه یافت نشد؛ پیش از ارسال دوباره این وضعیت را بررسی کنید.
        if message["statusCode"] == 8 {
            println!("{}: ثبت نشده", message["userTraceId"]);
            continue;
        }

        let code = message["statusCode"].as_i64().unwrap_or(-1);
        let again = if PENDING.contains(&code) {
            " (بعداً دوباره بپرسید)"
        } else {
            ""
        };
        println!(
            "{}: {}{}",
            message["userTraceId"],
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
