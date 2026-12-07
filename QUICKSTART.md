# Quickstart (Rust)

Goal: send your first SMS with the irnoti Rust SDK in about 5 minutes, without spending money.

Full call list: [docs/API.md](docs/API.md). Full API reference (the docs panel): [irnoti.com/docs](https://irnoti.com/docs).

## 1. Install

```bash
cargo add irnoti-sms
cargo add tokio --features rt-multi-thread,macros
cargo add serde_json
```

Requires a recent stable Rust and an async runtime (tokio).

## 2. Get an access key

In the irnoti panel create an **access key** (docs panel → *Authentication / Access keys*).

- `irn_test_…`: sandbox key. Nothing is sent, nothing is charged. **Start with this.**
- `irn_live_…`: real key. Sends real SMS and charges your wallet.

Keep it in an environment variable, never in source control or client-side code:

```bash
export IRNOTI_API_KEY=irn_test_xxxxxxxx
```

## 3. Send a test SMS (sandbox, free)

```rust
use serde_json::json;
use irnoti_sms::{Client, Error};

#[tokio::main]
async fn main() -> irnoti_sms::Result<()> {
    let irnoti = Client::new(std::env::var("IRNOTI_API_KEY").expect("set IRNOTI_API_KEY"))?;

    // How much would it cost? (no send, no charge)
    println!("{}", irnoti.sms().quote(json!({ "lineId": "sandbox", "to": "09121234567", "text": "Hello" })).await?);

    // Send. idempotencyKey makes retries safe: the same key never sends twice.
    match irnoti.sms().send(json!({ "lineId": "sandbox", "to": "09121234567", "text": "Hello", "idempotencyKey": "my-first-send" })).await {
        Ok(result) => println!("{result}"), // {"batchId":"…","count":1,"totalPrice":"…","replayed":false}
        Err(Error::Api(e)) => eprintln!("{} {} {}", e.status, e.code, e.message),
        Err(e) => return Err(e),
    }
    Ok(())
}
```

`totalPrice` is an integer amount in **Rial, returned as a string**: don't convert it to a float.

## 4. Go live

1. Switch to an `irn_live_…` key and drop `lineId: "sandbox"` (the server picks your default line, or pass a real line id).
2. Top up your wallet in the panel; sends fail with an *insufficient balance* error when it is empty.

3. Set up a webhook to receive delivery reports (`message.sent`, `message.delivered`, `message.failed`) and verify its signature with the SDK helper.

## Next

- Every other service (email, OTP verification, push, voice, AI, phonebook, VoIP, …) is on the same client: see [docs/API.md](docs/API.md).
- Other languages: [Node.js](https://github.com/irnoti/node-sdk) · [Python](https://github.com/irnoti/python-sdk) · [PHP](https://github.com/irnoti/php-sdk) · [Laravel](https://github.com/irnoti/laravel-sdk) · [Go](https://github.com/irnoti/go-sdk) · [.NET](https://github.com/irnoti/dotnet-sdk) · [Rust](https://github.com/irnoti/rust-sdk).
