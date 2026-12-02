// phonebook/contacts/remove - حذف مخاطبان یک گروه.
//
// شماره‌های mobiles از گروه مشخص‌شده حذف می‌شوند، نه خود گروه.
// نتیجه removed تعداد مخاطبان حذف‌شده را نشان می‌دهد.
//
// جز ureq به چیزی وابسته نیست؛ الگوی درخواست مانند نمونه‌های نسخه ۳ است.
//
//   PAYAM_RESAN_API_KEY=... PAYAM_RESAN_GROUP_ID=... cargo run --example v4-phonebook-contacts-remove

// docs:start
use std::error::Error;

fn main() -> Result<(), Box<dyn Error>> {
    let payload = ureq::json!({
        "apiKey": std::env::var("PAYAM_RESAN_API_KEY")?,
        "groupId": std::env::var("PAYAM_RESAN_GROUP_ID")?,
        "mobiles": [9121112222i64],
    });

    let response: ureq::serde_json::Value =
        ureq::post("https://www.payam-resan.com/uapi/v4/phonebook/contacts/remove")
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

    println!(
        "گروه {}، حذف‌شده: {}",
        response["result"]["groupId"], response["result"]["removed"]
    );

    Ok(())
}
// docs:end
