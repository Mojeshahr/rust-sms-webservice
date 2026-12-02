// SendMultiple - متن و خط فرستنده جدا برای هر گیرنده.
//
// برای پیام‌های شخصی‌سازی‌شده که یک متن مشترک ندارند.
// این متد در sandbox ارائه نمی‌شود؛ فقط روی سرور عملیاتی در دسترس است.
//
// جز ureq به چیزی وابسته نیست؛ الگوی درخواست مانند نمونه‌های نسخه ۳ است.
//
//   PAYAM_RESAN_API_KEY=... PAYAM_RESAN_SENDER=... cargo run --example v4-send-multiple

// docs:start
use std::error::Error;

fn main() -> Result<(), Box<dyn Error>> {
    let sender: i64 = std::env::var("PAYAM_RESAN_SENDER")?.parse()?;

    let payload = ureq::json!({
        "apiKey": std::env::var("PAYAM_RESAN_API_KEY")?,
        "recipients": [
            {
                "sender": sender,
                "destination": 9121112222i64,
                "text": "آقای محمدی، سفارش شما ارسال شد.",
                "userTraceId": "1001",
            },
            {
                "sender": sender,
                "destination": 9121113333i64,
                "text": "خانم رضایی، سفارش شما ارسال شد.",
                "userTraceId": "1002",
            },
        ],
    });

    let response: ureq::serde_json::Value =
        ureq::post("https://www.payam-resan.com/uapi/v4/SendMultiple")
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
