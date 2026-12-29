# irnoti-sms

[![crates.io](https://img.shields.io/crates/v/irnoti-sms.svg)](https://crates.io/crates/irnoti-sms) [![tests](https://github.com/irnoti/rust-sms-panel-api/actions/workflows/tests.yml/badge.svg)](https://github.com/irnoti/rust-sms-panel-api/actions/workflows/tests.yml) [![license](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE.md)

Rust SDK for the irnoti API (SMS panel services). Async (reqwest, rustls), `serde_json` values.

```bash
cargo add irnoti-sms
cargo add tokio --features rt-multi-thread,macros
```

```rust
use serde_json::json;
use irnoti_sms::{Client, Error};

#[tokio::main]
async fn main() -> irnoti_sms::Result<()> {
    let irnoti = Client::new(std::env::var("IRNOTI_API_KEY").unwrap())?; // Client::builder(key).base_url(..).timeout(..).retries(..) for options

    let quote = irnoti.sms().quote(json!({ "to": "09121234567", "text": "Hi" })).await?;           // exact price, no send
    let sent = irnoti.sms().send(json!({ "to": "09121234567", "text": "Hi", "idempotencyKey": "order-42" })).await; // single / bulk / group / scheduled
    irnoti.sms().pattern(json!({ "code": "k3f9a2", "to": "09121234567", "params": { "code": "4821" } })).await?;   // approved OTP template

    match sent {
        Err(Error::Api(e)) if e.is_insufficient_balance() => println!("top up"),
        other => { other?; }
    }
    println!("{quote}");
    Ok(())
}
```

Params are a `serde_json::Value` object with the API's field names (`lineId`, `scheduledAt`, …); path ids come first (`irnoti.sms().get_message("918")`); uploads take a `FileUpload`. Rust keywords get a trailing underscore (`move_`). Results are `serde_json::Value`; deserialize into your own type with `serde_json::from_value`. A call the SDK does not wrap yet: `irnoti.request("POST", "/path", vec![], Some(body))`. Multi-tenant: `irnoti.with_api_key(customer_key)?`.

Webhooks: `irnoti_sms::parse_webhook(raw_body, signature_header, secret, 300)`.

## Quickstart

New here? Follow **[QUICKSTART.md](QUICKSTART.md)**: install, get a key, send your first (free, sandbox) SMS in 5 minutes.

## What can this SDK do?

One client covers the whole irnoti API: **95 operations in 11 resources**. Each resource below maps to a section of the API docs at [irnoti.com/docs](https://irnoti.com/docs).

| Resource | Calls | Examples |
|---|---|---|
| `irnoti.sms()` | 12 | `sos`, `send`, `quote`, `pattern`, … |
| `irnoti.phonebook()` | 16 | `listGroups`, `createGroup`, `addContacts`, `getGroup`, … |
| `irnoti.broker()` | 13 | `list`, `get`, `create`, `rename`, … |
| `irnoti.wallet()` | 2 | `get`, `transactions` |
| `irnoti.verify()` | 9 | `info`, `create`, `list`, `get`, … |
| `irnoti.services()` | 13 | `availability`, `prices`, `intlRates`, `voicefiles`, … |
| `irnoti.voip()` | 5 | `price`, `call`, `calls`, `otp`, … |
| `irnoti.link_tracker()` | 5 | `send`, `holdouts`, `holdoutNow`, `campaigns`, … |
| `irnoti.number_banks()` | 4 | `list`, `facets`, `quote`, `send` |
| `irnoti.project_sms()` | 5 | `send`, `pattern`, `quote`, `messages`, … |
| `irnoti.bots()` | 11 | `info`, `list`, `get`, `customers`, … |

The complete list (every call with its HTTP route, scope and sandbox support) is in **[docs/API.md](docs/API.md)**. Every call is a thin wrapper over one HTTP endpoint and returns the API's JSON.

> Typical flow: list your lines → `sms.quote` → `sms.send` (with an `idempotencyKey`) → read the message or receive the webhook. Use an `irn_test_…` key and line `sandbox` while experimenting: nothing is sent or charged.

## Behaviour shared by all irnoti SDKs

- **Auth:** `Authorization: Bearer irn_live_…`. Use an `irn_test_…` key (with `lineId: "sandbox"` for SMS) to try the API for free. Keys carry scopes (`sms.send`, `sms.read`, `wallet.read`, `phonebook.read|write`, `bot.send|read`, `broker.read|write|request`, `verify.send|read`, `email.send|read|manage`, `tts.say`, `ai.*`, `video.create|read`, …); a missing scope is a `403`.
- **Money** is integer **Rial** returned as a **string** (`"1960"`): never parse it into a float.
- **Idempotency:** sends take an `idempotencyKey`; retrying with the same key never sends twice (`replayed: true`). Automatic retry rules: [docs/RELIABILITY.md](docs/RELIABILITY.md).
- **Errors:** one error type carrying the HTTP `status`, the API's machine `code` (`insufficient_balance`, `invalid_recipients`, `no_price`, … — empty for plain 401/403/404) and `details`, with helpers such as "insufficient balance", "rate limited" and "unauthenticated".
- **Limits:** SMS send 600 req/min, pattern 1200 req/min per IP (`429` when exceeded); other services have their own limits. See [docs/RELIABILITY.md](docs/RELIABILITY.md).
- **Webhooks:** verify the **raw** body against `X-Irnoti-Signature: t=<unix>,v1=<hex>` (HMAC-SHA256 of `"<t>.<body>"` with your `whsec_…` key); signatures older than 5 minutes are rejected.
- **Files and binary answers:** upload endpoints (phonebook CSV, email contacts) take a file; endpoints that answer with CSV, audio or video return text or bytes instead of JSON.
- Bot-builder creation/configuration and verify settings are panel-only; Telegram broker bots can be managed through the API.

## Reliability and API guarantees

| Question | Today |
|---|---|
| Stable API versioning? | `/v1`. Breaking changes get at least 6 months' notice, with `Deprecation` and `Sunset` headers. |
| Automated API contract tests? | Yes on the platform: routes, request schemas and the answers of the main endpoints. |
| Are breaking changes managed? | Yes: 6 months' notice. Pin the SDK version. |
| Same retry policy everywhere? | One rule for the server SDKs; mobile SDKs and webhooks have their own. This SDK retries once: safe calls, and a short `429`. |
| Rate limits per account, key, IP, service? | By client IP and endpoint, plus an optional daily quota per account. **Not** per access key. |
| Webhook retry and replay? | Retry: yes, 6 attempts over about 8.5 hours. Replay: yes, from the panel. |
| Published SLA / response time? | No. Live status: [irnoti.com/server-status](https://irnoti.com/server-status). |

Details: **[docs/RELIABILITY.md](docs/RELIABILITY.md)**.

Sibling SDKs: [Node.js](https://github.com/irnoti/node-sdk) · [Python](https://github.com/irnoti/python-sdk) · [PHP](https://github.com/irnoti/php-sdk) · [Laravel](https://github.com/irnoti/laravel-sdk) · [Go](https://github.com/irnoti/go-sdk) · [.NET](https://github.com/irnoti/dotnet-sdk) · [Rust](https://github.com/irnoti/rust-sdk). API reference: [irnoti.com/docs](https://irnoti.com/docs).

MIT licensed.
