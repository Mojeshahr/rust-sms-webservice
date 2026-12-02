// SendBulk - یک متن مشترک به چند گیرنده.
//
// کلید در بدنه JSON می‌رود و هر گیرنده شناسه پی‌گیری خودش را دارد.
// پس از timeout، پیش از ارسال دوباره StatusByUserTraceId را بپرسید.
//
// جز ureq به چیزی وابسته نیست؛ الگوی درخواست مانند نمونه‌های نسخه ۳ است.
//
//   PAYAM_RESAN_API_KEY=... PAYAM_RESAN_SENDER=... cargo run --example v4-send-bulk

// docs:start
use std::error::Error;

fn main() -> Result<(), Box<dyn Error>> {
    let sender: i64 = std::env::var("PAYAM_RESAN_SENDER")?.parse()?;

    let payload = ureq::json!({
        "apiKey": std::env::var("PAYAM_RESAN_API_KEY")?,
        "sender": sender,
        "text": "سفارش شما ثبت شد.",
        "recipients": [
            {
                "destination": 9121112222i64,
                "userTraceId": "1001",
            },
            {
                "destination": 9121113333i64,
                "userTraceId": "1002",
            },
        ],
        // وقت محلی تهران بدون Z یا offset؛ null یعنی ارسال فوری.
        "sendTime": null,
    });

    let response: ureq::serde_json::Value =
        ureq::post("https://www.payam-resan.com/uapi/v4/SendBulk")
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

    // شناسه‌های پیام و پی‌گیری رشته‌اند؛ آن‌ها را به عدد تبدیل نکنید.
    for message in response["result"].as_array().unwrap_or(&vec![]) {
        println!("{} => شناسه {}", message["userTraceId"], message["id"]);
        println!(
            "پارت: {}، هزینه: {} ریال",
            message["parts"], message["credit"]
        );
    }

    Ok(())
}
// docs:end
