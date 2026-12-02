// phonebook/contacts - افزودن یا ویرایش مخاطبان.
//
// اطلاعات شماره‌های موجود با مقدارهای جدید جایگزین می‌شود.
// groupId را از متد ساخت یا فهرست گروه‌ها بگیرید؛ errors خالی یعنی پذیرش همه ردیف‌ها.
//
// جز ureq به چیزی وابسته نیست؛ الگوی درخواست مانند نمونه‌های نسخه ۳ است.
//
//   PAYAM_RESAN_API_KEY=... PAYAM_RESAN_GROUP_ID=... cargo run --example v4-phonebook-contacts

// docs:start
use std::error::Error;

fn main() -> Result<(), Box<dyn Error>> {
    let payload = ureq::json!({
        "apiKey": std::env::var("PAYAM_RESAN_API_KEY")?,
        "groupId": std::env::var("PAYAM_RESAN_GROUP_ID")?,
        "contacts": [
            {
                "mobile": 9121112222i64,
                "firstName": "علی",
                "lastName": "احمدی",
            },
        ],
    });

    let response: ureq::serde_json::Value =
        ureq::post("https://www.payam-resan.com/uapi/v4/phonebook/contacts")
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
