use std::fmt;

use serde_json::Value;

/// Everything a call can fail with.
#[derive(Debug)]
pub enum Error {
    /// The API answered with a non-2xx status.
    Api(ApiError),
    /// The request could not be sent or the answer could not be read.
    Transport(reqwest::Error),
    /// The answer was not the JSON the SDK expected.
    Json(serde_json::Error),
    /// The arguments cannot be turned into a request (for example, params that are not a JSON object).
    InvalidParams(String),
}

/// A non-2xx answer. `code` is the API's machine-readable code (empty for plain 401/403/404 answers).
#[derive(Debug, Clone)]
pub struct ApiError {
    pub status: u16,
    pub code: String,
    pub message: String,
    /// Invalid numbers, missing template params or per-field validation errors.
    pub details: Option<Value>,
}

impl ApiError {
    pub(crate) fn from_response(status: u16, raw: &[u8]) -> Self {
        let body: Value = serde_json::from_slice(raw).unwrap_or(Value::Null);
        let message = match body.get("message") {
            Some(Value::String(s)) if !s.is_empty() => s.clone(),
            Some(Value::Array(a)) => a
                .iter()
                .map(|v| {
                    v.as_str()
                        .map(str::to_owned)
                        .unwrap_or_else(|| v.to_string())
                })
                .collect::<Vec<_>>()
                .join(" "),
            _ => format!("irnoti API error (HTTP {status})"),
        };
        ApiError {
            status,
            code: body
                .get("code")
                .and_then(Value::as_str)
                .unwrap_or_default()
                .to_owned(),
            message,
            details: body.get("details").cloned(),
        }
    }

    pub fn is_validation_error(&self) -> bool {
        matches!(
            self.code.as_str(),
            "validation_error" | "invalid_recipients" | "missing_params"
        )
    }
    pub fn is_invalid_recipients(&self) -> bool {
        self.code == "invalid_recipients"
    }
    pub fn is_insufficient_balance(&self) -> bool {
        self.status == 402 || self.code == "insufficient_balance"
    }
    pub fn is_no_price(&self) -> bool {
        self.code == "no_price"
    }
    pub fn is_rate_limited(&self) -> bool {
        self.status == 429
    }
    pub fn is_unauthenticated(&self) -> bool {
        self.status == 401
    }
    pub fn is_forbidden(&self) -> bool {
        self.status == 403
    }
    pub fn is_not_found(&self) -> bool {
        self.status == 404
    }
    pub fn is_conflict(&self) -> bool {
        self.status == 409
    }
    pub fn is_server_error(&self) -> bool {
        self.status >= 500
    }
}

impl fmt::Display for ApiError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.code.is_empty() {
            write!(f, "irnoti: {} (HTTP {})", self.message, self.status)
        } else {
            write!(
                f,
                "irnoti: {} (HTTP {}, {})",
                self.message, self.status, self.code
            )
        }
    }
}

impl std::error::Error for ApiError {}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::Api(e) => e.fmt(f),
            Error::Transport(e) => write!(f, "irnoti: {e}"),
            Error::Json(e) => write!(f, "irnoti: invalid JSON answer: {e}"),
            Error::InvalidParams(m) => write!(f, "irnoti: {m}"),
        }
    }
}

impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Error::Api(e) => Some(e),
            Error::Transport(e) => Some(e),
            Error::Json(e) => Some(e),
            Error::InvalidParams(_) => None,
        }
    }
}

impl From<reqwest::Error> for Error {
    fn from(e: reqwest::Error) -> Self {
        Error::Transport(e)
    }
}

impl From<serde_json::Error> for Error {
    fn from(e: serde_json::Error) -> Self {
        Error::Json(e)
    }
}

impl Error {
    /// The API error, when the call failed with a non-2xx status.
    pub fn api(&self) -> Option<&ApiError> {
        match self {
            Error::Api(e) => Some(e),
            _ => None,
        }
    }
}

pub type Result<T> = std::result::Result<T, Error>;
