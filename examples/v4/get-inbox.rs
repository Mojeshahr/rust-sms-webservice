// GetInbox - پیام‌های ورودی خوانده‌نشده.
//
// پیام‌های بازگشتی خوانده‌شده محسوب می‌شوند؛ آن‌ها را بلافاصله ذخیره کنید.
// در cron اجرا کنید، نه با هر بار نمایش صفحه. فیلد فرستنده در v4 برابر from است.
//
// جز ureq به چیزی وابسته نیست؛ الگوی درخواست مانند نمونه‌های نسخه ۳ است.
//
//   PAYAM_RESAN_API_KEY=... cargo run --example v4-get-inbox

// docs:start
use std::error::Error;

fn main() -> Result<(), Box<dyn Error>> {
    let payload = ureq::json!({
        "apiKey": std::env::var("PAYAM_RESAN_API_KEY")?,
    });

    let response: ureq::serde_json::Value =
        ureq::post("https://www.payam-resan.com/uapi/v4/GetInbox")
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

    for sms in response["result"].as_array().unwrap_or(&vec![]) {
        // فیلد فرستنده در نسخه ۴ from است؛ زمان به وقت تهران است.
        println!(
            "{}  {}  {} -> {}: {}",
            sms["id"],
            sms["time"].as_str().unwrap_or(""),
            sms["from"],
            sms["to"],
            sms["text"].as_str().unwrap_or("")
        );
    }

    Ok(())
}
// docs:end
