//! irnoti-sms: Rust SDK for the irnoti API (SMS panel services).
//!
//! ```no_run
//! # async fn run() -> irnoti_sms::Result<()> {
//! use serde_json::json;
//!
//! let irnoti = irnoti_sms::Client::new(std::env::var("IRNOTI_API_KEY").unwrap())?;
//! let quote = irnoti.sms().quote(json!({ "to": "09121234567", "text": "Hi" })).await?;
//! let sent = irnoti.sms().send(json!({ "to": "09121234567", "text": "Hi", "idempotencyKey": "order-42" })).await?;
//! # Ok(()) }
//! ```
//!
//! Every call is `async` and returns the decoded JSON ([`serde_json::Value`]); CSV answers come back as a JSON string and
//! file answers (`tts().say_post`, `video().file`) as `Vec<u8>`. Failures are [`Error`]; for non-2xx answers see [`ApiError`].

mod client;
mod error;
mod resources;
mod transport;
mod webhook;

pub use client::{Client, ClientBuilder};
pub use error::{ApiError, Error, Result};
pub use resources::*;
pub use serde_json::json;
pub use transport::FileUpload;
pub use webhook::{parse_webhook, verify_webhook, WebhookError, WebhookEvent};

#[cfg(test)]
mod tests {
    use super::webhook::verify_at;

    #[test]
    fn signature_header_parsing_is_strict() {
        assert!(!verify_at(b"{}", "", "s", 300, 1));
        assert!(!verify_at(b"{}", "t=1,v1=zz", "s", 300, 1));
        assert!(!verify_at(b"{}", "t=1", "s", 300, 1));
    }
}
