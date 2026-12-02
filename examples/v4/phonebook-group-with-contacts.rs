// phonebook/group-with-contacts - ساخت گروه همراه مخاطبان.
//
// شماره نامعتبر کل درخواست را رد می‌کند و شماره تکراری یک بار ذخیره می‌شود.
// تعداد ردیف‌ها، تعداد درج‌شده و خطاهای ردیف‌ها را هم بررسی کنید.
//
// جز ureq به چیزی وابسته نیست؛ الگوی درخواست مانند نمونه‌های نسخه ۳ است.
//
//   PAYAM_RESAN_API_KEY=... cargo run --example v4-phonebook-group-with-contacts

// docs:start
use std::error::Error;

fn main() -> Result<(), Box<dyn Error>> {
    let payload = ureq::json!({
        "apiKey": std::env::var("PAYAM_RESAN_API_KEY")?,
        "name": "مشتریان نمونه",
        "contacts": [
            {
                "mobile": 9121112222i64,
                "firstName": "علی",
                "lastName": "احمدی",
            },
        ],
    });

    let response: ureq::serde_json::Value =
        ureq::post("https://www.payam-resan.com/uapi/v4/phonebook/group-with-contacts")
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

    println!("شناسه گروه: {}", response["result"]["groupId"]);
    println!(
        "ردیف‌ها: {}، درج‌شده: {}",
        response["result"]["totalRows"], response["result"]["inserted"]
    );
    for row in response["result"]["errors"].as_array().unwrap_or(&vec![]) {
        println!(
            "ردیف {}: {}",
            row["index"],
            row["title"].as_str().unwrap_or("")
        );
        for problem in row["problems"].as_array().unwrap_or(&vec![]) {
            println!("  {}", problem.as_str().unwrap_or(""));
        }
    }
    if response["result"]["errors"]
        .as_array()
        .is_some_and(|errors| !errors.is_empty())
    {
        std::process::exit(1);
    }

    Ok(())
}
// docs:end
