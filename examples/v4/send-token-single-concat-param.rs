// SendTokenSingleConcatParam - پارامترهای قالب در یک رشته.
//
// مقدارها با ; و به ترتیب شماره جای‌گاه در p قرار می‌گیرند.
// نام ورودی در POST برابر p و در GET برابر P است؛ شناسه پی‌گیری ورودی ندارد.
//
// جز ureq به چیزی وابسته نیست؛ الگوی درخواست مانند نمونه‌های نسخه ۳ است.
//
//   PAYAM_RESAN_API_KEY=... cargo run --example v4-send-token-single-concat-param

// docs:start
use std::error::Error;

fn main() -> Result<(), Box<dyn Error>> {
    let payload = ureq::json!({
        "apiKey": std::env::var("PAYAM_RESAN_API_KEY")?,
        "templateKey": std::env::var("PAYAM_RESAN_TEMPLATE_KEY").unwrap_or_else(|_| "verifycode".into()),
        "destination": 9121112222i64,
        "p": "123456",
    });

    let response: ureq::serde_json::Value =
        ureq::post("https://www.payam-resan.com/uapi/v4/SendTokenSingleConcatParam")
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
        println!(
            "خط: {}، متن نهایی: {}",
            message["sender"],
            message["finalText"].as_str().unwrap_or("")
        );
    }

    Ok(())
}
// docs:end
