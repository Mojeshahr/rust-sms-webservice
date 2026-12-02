<div align="center">

<a href="https://payam-resan.com">
  <img src=".github/assets/logo.svg" width="64" height="64" alt="Payam Resan">
</a>

<h1>Rust examples for the Payam Resan SMS web service</h1>

Talk to the <a href="https://payam-resan.com"><b>Payam Resan SMS panel</b></a> from Rust<br>
One runnable file per API method

[![API](https://img.shields.io/badge/API-V3%20%7C%20V4-0a7cbd)](https://payam-resan.com)
[![Rust](https://img.shields.io/badge/Rust-2021-dea584)](https://www.rust-lang.org)
[![Dependency](https://img.shields.io/badge/dependency-ureq-2ea44f)](https://crates.io/crates/ureq)
[![License](https://img.shields.io/badge/license-MIT-6e7781)](LICENSE)

<a href="README.md">فارسی</a> · <b>English</b>

</div>

<sub>Looking for another language? The same examples exist for the others at
[github.com/Mojeshahr](https://github.com/Mojeshahr).</sub>

---

## Quick start

```bash
git clone https://github.com/Mojeshahr/rust-sms-webservice.git
cd rust-sms-webservice

export PAYAM_RESAN_API_KEY='123456-XXXXXXXXXXXXXXX'
export PAYAM_RESAN_SENDER='30004040'

cargo run --example account-info
```

Start with `account-info`. It sends nothing, spends no credit, and if it
answers then both the key and the connection are fine.

## Why one dependency

Rust has neither an HTTP client nor a JSON parser in its standard library, so
unlike the PHP, Python, Node and C# examples these cannot have none. They have
one.

`ureq` with the `json` feature covers both, because it re-exports serde_json:
`ureq::json!` builds the body and `ureq::serde_json::Value` reads the response.

It is blocking on purpose. `reqwest` would pull in an async runtime, and an
example opening with `#[tokio::main]` teaches the runtime before it teaches the
API.

## Before sending anything real

There is a sandbox server that answers exactly like production but sends no
message and spends no credit. Swap `V3` for `V3SandBox` in the URL.
`TokenList` returns mock templates there; use production for the account's
real templates. Sandbox success does not validate a production key.

For V4, replace the base `https://www.payam-resan.com/uapi/v4` with
`https://www.payam-resan.com/uapi/v4/sandbox`. `SendMultiple` is unavailable
in the V4 sandbox.

## V3 methods

| Example | Method | What it does |
|---|---|---|
| [account-info.rs](examples/v3/account-info.rs) | `AccountInfo` | Credit and active lines |
| [send.rs](examples/v3/send.rs) | `Send` | Simple send over `GET` |
| [send-bulk.rs](examples/v3/send-bulk.rs) | `SendBulk` | One text to many recipients, with tracking ids |
| [send-multiple.rs](examples/v3/send-multiple.rs) | `SendMultiple` | A separate text per recipient |
| [token-list.rs](examples/v3/token-list.rs) | `TokenList` | The account's templates |
| [send-token-single.rs](examples/v3/send-token-single.rs) | `SendTokenSingle` | Send a template to one number |
| [send-token-single-get.rs](examples/v3/send-token-single-get.rs) | `SendTokenSingle` | The same, over `GET` |
| [send-token-single-concat-param.rs](examples/v3/send-token-single-concat-param.rs) | `SendTokenSingleConcatParam` | Template values in one semicolon-separated `p` string |
| [send-token-single-concat-param-get.rs](examples/v3/send-token-single-concat-param-get.rs) | `SendTokenSingleConcatParam` | The same, over `GET` |
| [send-token-multi.rs](examples/v3/send-token-multi.rs) | `SendTokenMulti` | One template, many recipients |
| [status-by-id.rs](examples/v3/status-by-id.rs) | `StatusById` | Status by the service's id |
| [status-by-user-trace-id.rs](examples/v3/status-by-user-trace-id.rs) | `StatusByUserTraceId` | Status by your own id |
| [get-inbox.rs](examples/v3/get-inbox.rs) | `GetInbox` | Messages people sent to your lines |

Run any of them with `cargo run --example <name>`, without the extension.

## V4 methods

V4 keeps the same blocking `ureq` implementation and single dependency.
Its Cargo names use a `v4-` prefix:

```bash
cargo run --example v4-get-account-info
```

Start with this account query; it sends no message. V4 JSON uses `apiKey`,
`success`, `errorCode`, `error`, `moreInfo`, and `result`. Message and trace
ids are strings; phone numbers remain `i64`. Amounts are in rials.
Template GET parameters use `P1` through `P10` or `P`; JSON uses `p1`
through `p10` or `p`.

| Example | Method | What it does |
|---|---|---|
| [get-account-info.rs](examples/v4/get-account-info.rs) | `GetAccountInfo` | Credit and permitted sender lines |
| [send.rs](examples/v4/send.rs) | `Send` | One text to several recipients over `POST` |
| [send-bulk.rs](examples/v4/send-bulk.rs) | `SendBulk` | One text with tracking ids and optional scheduling |
| [send-multiple.rs](examples/v4/send-multiple.rs) | `SendMultiple` | Separate text and sender per recipient |
| [get-token.rs](examples/v4/get-token.rs) | `GetToken` | Templates and approval status |
| [send-token-single.rs](examples/v4/send-token-single.rs) | `SendTokenSingle` | Template to one number |
| [send-token-single-get.rs](examples/v4/send-token-single-get.rs) | `SendTokenSingle` | The same, over `GET` |
| [send-token-single-concat-param.rs](examples/v4/send-token-single-concat-param.rs) | `SendTokenSingleConcatParam` | Semicolon-separated template values |
| [send-token-single-concat-param-get.rs](examples/v4/send-token-single-concat-param-get.rs) | `SendTokenSingleConcatParam` | The same, over `GET` |
| [send-token-multi.rs](examples/v4/send-token-multi.rs) | `SendTokenMulti` | Template to multiple recipients with tracking ids |
| [send-otp.rs](examples/v4/send-otp.rs) | `SendOtp` | Code without a custom template |
| [send-voice-otp.rs](examples/v4/send-voice-otp.rs) | `SendVoiceOtp` | Code by voice call |
| [status-by-id.rs](examples/v4/status-by-id.rs) | `StatusById` | Delivery status by message id |
| [status-by-user-trace-id.rs](examples/v4/status-by-user-trace-id.rs) | `StatusByUserTraceId` | Delivery status by your own id |
| [get-inbox.rs](examples/v4/get-inbox.rs) | `GetInbox` | Unread incoming messages; store immediately |
| [phonebook-groups.rs](examples/v4/phonebook-groups.rs) | `phonebook/groups` | List contact groups |
| [phonebook-group.rs](examples/v4/phonebook-group.rs) | `phonebook/group` | Create a group |
| [phonebook-group-with-contacts.rs](examples/v4/phonebook-group-with-contacts.rs) | `phonebook/group-with-contacts` | Create a group with contacts |
| [phonebook-contacts.rs](examples/v4/phonebook-contacts.rs) | `phonebook/contacts` | Add or update contacts |
| [phonebook-contacts-remove.rs](examples/v4/phonebook-contacts-remove.rs) | `phonebook/contacts/remove` | Remove contacts from a group |
| [campaign-draft.rs](examples/v4/campaign-draft.rs) | `campaign/draft` | Draft and cost estimate without sending |
| [campaign-draft-finalize.rs](examples/v4/campaign-draft-finalize.rs) | `campaign/draft/finalize` | Finalize a draft for sending |
| [campaign-submit.rs](examples/v4/campaign-submit.rs) | `campaign/submit` | Create and finalize in one request |
| [campaign-get.rs](examples/v4/campaign-get.rs) | `campaign/get` | Progress and net cost |
| [campaign-search.rs](examples/v4/campaign-search.rs) | `campaign/search` | Search campaigns with pagination |
| [campaign-recipients.rs](examples/v4/campaign-recipients.rs) | `campaign/recipients` | Paginated recipient statuses |

Template examples read `PAYAM_RESAN_TEMPLATE_KEY`, defaulting to `verifycode`.
Use a template approved for your account. Contact updates and removal need
`PAYAM_RESAN_GROUP_ID`; campaign queries and draft finalization need
`PAYAM_RESAN_CAMPAIGN_ID`. Obtain these ids from the corresponding create or
list responses. See [.env.example](.env.example).

Scheduling uses Tehran local time (`YYYY-MM-DDTHH:mm:ss`, without `Z` or an
offset); `sendTime: null` means immediate sending. Campaign recipient lists
are ready after `recipientsSeeded: true`; pagination starts at page 1.

## Using this in your own project

The examples depend on nothing in this repository, so copying the body of `main`
into your own code is enough. Add the dependency with:

```toml
[dependencies]
ureq = { version = "2", features = ["json"] }
```

If your project is async and already uses `reqwest`, change only the sending
layer; the request shape and the response check are the same.

Every example sends the `source-app: fsc-rust` header to identify this
repository in request reports. The API key remains in the method's body or query.

## V3 things that will save you time

**Inspect the HTTP status and the `Success` field.** All V3 and V4 operations
document `200`, `429`, and `default` responses; non-2xx replies may lack the
normal envelope. Check `Success` in V3 and `success` in V4 even on HTTP `200`.

**ureq turns a non-2xx status into an error by itself.** A wrong URL therefore
surfaces as a transport error naming the status, rather than reaching the
`Success` check. Both paths end in a readable message.

**Recipient numbers carry no leading zero.** Use `9121112222`, or
`989121112222` with the country code. A number that does not start with `9` or
`989` returns error code `13`.

**Do not encode the text twice.** In `send.rs`, `query` already does it once.
Encode it yourself beforehand and the message arrives full of `%D8`.

**Send a unique `UserTraceId` per recipient.** After a timeout it is the only
way to learn whether the message was registered.

## Key safety

The key is a secret. It does not belong in a code repository, in browser
JavaScript, or in a mobile app bundle. It belongs in an environment variable,
which is where every example here reads it from.

If a key leaks, issue a new one from the panel. A deleted key never comes back.

## Layout

| Path | What it holds |
|---|---|
| `Cargo.toml` | The one dependency, and one `[[example]]` block per method |
| `examples/v3/` | One self-contained example per service operation |
| `examples/v4/` | V4 examples, registered as `v4-<name>` |
| `.env.example` | The environment variables the examples read |

The `v3` in the path is deliberate. A new service version means a new
`examples/v<n>/`, with the existing folder left alone.

## Documentation and support

The full guide to the web service is at
[docs.payam-resan.com](https://docs.payam-resan.com), and the machine-readable
OpenAPI description is in
[sms-webservice-spec](https://github.com/Mojeshahr/sms-webservice-spec).

Question or bug? [Open an issue](https://github.com/Mojeshahr/rust-sms-webservice/issues)
or contact [support](https://payam-resan.com).

## License

Released under the MIT license. Full text in [`LICENSE`](LICENSE).

<br>
<div align="center">
  <sub>
    <img src=".github/assets/logo.svg" width="16" height="16" alt="" align="top">
    &nbsp;<b>Payam Resan SMS Panel - Moje Shahr</b>&nbsp;
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset=".github/assets/mojeshahr-dark.svg">
      <img src=".github/assets/mojeshahr-light.svg" width="16" height="16" alt="" align="top">
    </picture>
  </sub>
  <br>
  <sub>
    <a href="https://payam-resan.com">payam-resan.com</a>
    &nbsp;·&nbsp;
    <a href="https://mojeshahr.ir">mojeshahr.ir</a>
  </sub>
</div>
