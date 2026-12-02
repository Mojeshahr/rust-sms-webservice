// GetAccountInfo - اعتبار و خطوط مجاز کلید.
//
// برای آزمودن اتصال، این متد را اول اجرا کنید؛ چیزی ارسال نمی‌کند.
// مبلغ credit به ریال است و availableSenders خطوط مجاز همین کلید هستند.
//
// جز ureq به چیزی وابسته نیست؛ الگوی درخواست مانند نمونه‌های نسخه ۳ است.
//
//   PAYAM_RESAN_API_KEY=... cargo run --example v4-get-account-info

// docs:start
use std::error::Error;

fn main() -> Result<(), Box<dyn Error>> {
    let payload = ureq::json!({
        "apiKey": std::env::var("PAYAM_RESAN_API_KEY")?,
    });

    let response: ureq::serde_json::Value =
        ureq::post("https://www.payam-resan.com/uapi/v4/GetAccountInfo")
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

    println!("اعتبار: {} ریال", response["result"]["credit"]);
    for line in response["result"]["availableSenders"]
        .as_array()
        .unwrap_or(&vec![])
    {
        println!("خط: {}", line);
    }

    Ok(())
}
// docs:end
