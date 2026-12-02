// SendTokenSingleConcatParam - پارامترهای قالب در نشانی.
//
// نام رشته در query برابر P است و مقدارها با ; جدا می‌شوند.
// POST ترجیح دارد؛ کلید و پارامترها در GET داخل نشانی و لاگ ثبت می‌شوند.
//
// جز ureq به چیزی وابسته نیست؛ الگوی درخواست مانند نمونه‌های نسخه ۳ است.
//
//   PAYAM_RESAN_API_KEY=... cargo run --example v4-send-token-single-concat-param-get

// docs:start
use std::error::Error;

fn main() -> Result<(), Box<dyn Error>> {
    let api_key = std::env::var("PAYAM_RESAN_API_KEY")?;
    let template_key =
        std::env::var("PAYAM_RESAN_TEMPLATE_KEY").unwrap_or_else(|_| "verifycode".into());

    // query مقدارهای قالب را دقیقاً یک بار encode می‌کند.
    let response: ureq::serde_json::Value =
        ureq::get("https://www.payam-resan.com/uapi/v4/SendTokenSingleConcatParam")
            .set("source-app", "fsc-rust")
            .query("ApiKey", &api_key)
            .query("TemplateKey", &template_key)
            .query("Destination", "9121112222")
            .query("P", "123456")
            .call()?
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
