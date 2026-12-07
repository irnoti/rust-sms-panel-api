use std::time::{SystemTime, UNIX_EPOCH};

use hmac::{Hmac, Mac};
use serde::Deserialize;
use serde_json::Value;
use sha2::Sha256;

/// A delivery webhook (`message.sent`, `message.delivered`, `message.failed`, …).
#[derive(Debug, Clone, Deserialize)]
pub struct WebhookEvent {
    pub id: String,
    pub event: String,
    #[serde(rename = "createdAt")]
    pub created_at: String,
    pub data: Value,
}

/// Why a webhook was refused.
#[derive(Debug)]
pub enum WebhookError {
    InvalidSignature,
    InvalidBody(serde_json::Error),
}

impl std::fmt::Display for WebhookError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            WebhookError::InvalidSignature => f.write_str("Invalid irnoti webhook signature"),
            WebhookError::InvalidBody(e) => write!(f, "webhook body is not valid JSON: {e}"),
        }
    }
}

impl std::error::Error for WebhookError {}

/// Checks `X-Irnoti-Signature: t=<unix>,v1=<hex>`: HMAC-SHA256 of `"<t>.<raw body>"` with your `whsec_…` key.
/// Pass the RAW request body. `tolerance_secs` is the accepted clock skew (use 300 for the default of 5 minutes).
pub fn verify_webhook(
    raw_body: &[u8],
    signature_header: &str,
    secret: &str,
    tolerance_secs: u64,
) -> bool {
    verify_at(raw_body, signature_header, secret, tolerance_secs, now())
}

/// Verify and decode in one step.
pub fn parse_webhook(
    raw_body: &[u8],
    signature_header: &str,
    secret: &str,
    tolerance_secs: u64,
) -> Result<WebhookEvent, WebhookError> {
    if !verify_webhook(raw_body, signature_header, secret, tolerance_secs) {
        return Err(WebhookError::InvalidSignature);
    }
    serde_json::from_slice(raw_body).map_err(WebhookError::InvalidBody)
}

fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

pub(crate) fn verify_at(
    raw_body: &[u8],
    header: &str,
    secret: &str,
    tolerance_secs: u64,
    now: u64,
) -> bool {
    let mut t = None;
    let mut v1 = None;
    for part in header.split(',') {
        match part.split_once('=') {
            Some(("t", v)) => t = v.parse::<u64>().ok(),
            Some(("v1", v)) => v1 = Some(v),
            _ => return false,
        }
    }
    let (Some(t), Some(v1)) = (t, v1) else {
        return false;
    };
    if v1.len() != 64 || now.abs_diff(t) > tolerance_secs {
        return false;
    }
    let Ok(sig) = hex::decode(v1) else {
        return false;
    };
    let Ok(mut mac) = Hmac::<Sha256>::new_from_slice(secret.as_bytes()) else {
        return false;
    };
    mac.update(t.to_string().as_bytes());
    mac.update(b".");
    mac.update(raw_body);
    mac.verify_slice(&sig).is_ok()
}
