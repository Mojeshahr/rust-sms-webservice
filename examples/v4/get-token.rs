// GetToken - فهرست قالب‌ها و وضعیت تأیید آن‌ها.
//
// این متد توکن ورود تولید نمی‌کند؛ key و textTemplate و status را می‌دهد.
// در نسخه ۴، وضعیت ۴ یعنی رد قطعی؛ فیلد voiceTemplate در این پاسخ وجود ندارد.
//
// جز ureq به چیزی وابسته نیست؛ الگوی درخواست مانند نمونه‌های نسخه ۳ است.
//
//   PAYAM_RESAN_API_KEY=... cargo run --example v4-get-token

// docs:start
use std::error::Error;

fn main() -> Result<(), Box<dyn Error>> {
    let payload = ureq::json!({
        "apiKey": std::env::var("PAYAM_RESAN_API_KEY")?,
    });

    let response: ureq::serde_json::Value =
        ureq::post("https://www.payam-resan.com/uapi/v4/GetToken")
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

    for template in response["result"].as_array().unwrap_or(&vec![]) {
        let sendable = if template["status"] == 2 {
            "قابل ارسال"
        } else {
            "قابل ارسال نیست"
        };
        println!(
            "{} ({}): {}",
            template["key"].as_str().unwrap_or(""),
            sendable,
            template["textTemplate"].as_str().unwrap_or("")
        );
    }

    Ok(())
}
// docs:end
