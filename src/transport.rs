use std::time::Duration;

use serde_json::{Map, Value};

use crate::error::{ApiError, Error, Result};

pub(crate) const DEFAULT_BASE_URL: &str = "https://api.irnoti.com";

/// A file for multipart endpoints (phonebook CSV, email contacts, speech-to-text audio…).
#[derive(Debug, Clone)]
pub struct FileUpload {
    pub name: String,
    pub content_type: String,
    pub data: Vec<u8>,
}

impl FileUpload {
    pub fn new(name: impl Into<String>, data: impl Into<Vec<u8>>) -> Self {
        FileUpload {
            name: name.into(),
            content_type: "application/octet-stream".into(),
            data: data.into(),
        }
    }

    pub fn content_type(mut self, content_type: impl Into<String>) -> Self {
        self.content_type = content_type.into();
        self
    }
}

/// Static description of one endpoint; produced by the generator.
pub(crate) struct Op {
    pub method: &'static str,
    pub path: &'static str,
    pub query: &'static [&'static str],
}

pub(crate) struct Reply {
    pub content_type: String,
    pub body: Vec<u8>,
}

impl Reply {
    pub(crate) fn into_value(self) -> Result<Value> {
        if self.body.is_empty() {
            return Ok(Value::Null);
        }
        let ct = self.content_type.to_ascii_lowercase();
        if ct.is_empty() || ct.contains("json") {
            return match serde_json::from_slice(&self.body) {
                Ok(v) => Ok(v),
                Err(_) => Ok(Value::String(
                    String::from_utf8_lossy(&self.body).into_owned(),
                )),
            };
        }
        // text (CSV…) or any other answer: the text of the body
        Ok(Value::String(
            String::from_utf8_lossy(&self.body).into_owned(),
        ))
    }
}

pub(crate) struct Transport {
    pub(crate) api_key: String,
    pub(crate) base: String,
    pub(crate) retries: u32,
    pub(crate) http: reqwest::Client,
}

enum Payload {
    None,
    Json(Vec<u8>),
    Multipart {
        fields: Vec<(String, String)>,
        files: Vec<(String, FileUpload)>,
    },
}

fn query_pairs(k: &str, v: &Value, out: &mut Vec<(String, String)>) {
    match v {
        Value::Null => {}
        Value::Array(a) => a.iter().for_each(|x| query_pairs(k, x, out)),
        Value::String(s) => out.push((k.into(), s.clone())),
        Value::Object(_) => out.push((k.into(), v.to_string())),
        other => out.push((k.into(), other.to_string())),
    }
}

impl Transport {
    /// Calls a generated operation: fills the path, then sorts `params` into query / headers / files / JSON body.
    pub(crate) async fn call(
        &self,
        op: &Op,
        path_args: &[&str],
        params: Value,
        files: Vec<(&'static str, FileUpload)>,
    ) -> Result<Reply> {
        let mut path = op.path.to_string();
        for a in path_args {
            let (Some(i), Some(j)) = (path.find('{'), path.find('}')) else {
                break;
            };
            path.replace_range(i..=j, &encode_segment(a));
        }
        let map = match params {
            Value::Null => Map::new(),
            Value::Object(m) => m,
            _ => return Err(Error::InvalidParams("params must be a JSON object".into())),
        };
        let read_only = op.method == "GET" || op.method == "HEAD";
        let mut query = Vec::new();
        let mut body = Map::new();
        let mut headers = Vec::new();
        for (k, v) in map {
            if v.is_null() {
                continue;
            }
            if k == "idempotencyKey" {
                if let Value::String(s) = &v {
                    headers.push(("Idempotency-Key".to_string(), s.clone()));
                }
            } else if read_only || op.query.contains(&k.as_str()) {
                query_pairs(&k, &v, &mut query);
            } else {
                body.insert(k, v);
            }
        }
        let payload = if !files.is_empty() {
            let fields = body
                .into_iter()
                .map(|(k, v)| {
                    (
                        k,
                        match v {
                            Value::String(s) => s,
                            o => o.to_string(),
                        },
                    )
                })
                .collect();
            Payload::Multipart {
                fields,
                files: files.into_iter().map(|(n, f)| (n.to_string(), f)).collect(),
            }
        } else if matches!(op.method, "POST" | "PUT" | "PATCH") || !body.is_empty() {
            Payload::Json(serde_json::to_vec(&Value::Object(body))?)
        } else {
            Payload::None
        };
        self.send(op.method, &path, &query, headers, payload).await
    }

    pub(crate) async fn raw(
        &self,
        method: &str,
        path: &str,
        query: Vec<(String, String)>,
        body: Option<Value>,
        headers: Vec<(String, String)>,
    ) -> Result<Reply> {
        let payload = match body {
            Some(b) => Payload::Json(serde_json::to_vec(&b)?),
            None => Payload::None,
        };
        self.send(&method.to_ascii_uppercase(), path, &query, headers, payload)
            .await
    }

    async fn send(
        &self,
        method: &str,
        path: &str,
        query: &[(String, String)],
        headers: Vec<(String, String)>,
        payload: Payload,
    ) -> Result<Reply> {
        let url = format!("{}/v1{}", self.base, path);
        let m = reqwest::Method::from_bytes(method.as_bytes())
            .map_err(|e| Error::InvalidParams(e.to_string()))?;
        // A network error or 5xx leaves the outcome unknown: only calls safe to repeat are sent again.
        let idempotent =
            headers.iter().any(|(k, _)| k == "Idempotency-Key") && is_idempotent_path(path);
        let repeatable = method == "GET" || method == "HEAD" || idempotent;
        let attempts = 1 + self.retries;
        let mut last: Option<Error> = None;
        for i in 0..attempts {
            let mut req = self
                .http
                .request(m.clone(), &url)
                .bearer_auth(&self.api_key)
                .header("Accept", "application/json");
            if !query.is_empty() {
                req = req.query(query);
            }
            for (k, v) in &headers {
                req = req.header(k.as_str(), v.as_str());
            }
            req = match &payload {
                Payload::None => req,
                Payload::Json(b) => req
                    .header("Content-Type", "application/json")
                    .body(b.clone()),
                Payload::Multipart { fields, files } => {
                    let mut form = reqwest::multipart::Form::new();
                    for (k, v) in fields {
                        form = form.text(k.clone(), v.clone());
                    }
                    for (n, f) in files {
                        let part = reqwest::multipart::Part::bytes(f.data.clone())
                            .file_name(f.name.clone())
                            .mime_str(&f.content_type)
                            .map_err(Error::Transport)?;
                        form = form.part(n.clone(), part);
                    }
                    req.multipart(form)
                }
            };
            let res = match req.send().await {
                Ok(r) => r,
                Err(e) if repeatable => {
                    last = Some(Error::Transport(e));
                    continue;
                }
                Err(e) => return Err(Error::Transport(e)),
            };
            let status = res.status().as_u16();
            let retry_after = res
                .headers()
                .get("retry-after")
                .and_then(|v| v.to_str().ok())
                .and_then(|v| v.parse::<u64>().ok());
            let content_type = res
                .headers()
                .get("content-type")
                .and_then(|v| v.to_str().ok())
                .unwrap_or("")
                .to_string();
            let body = res.bytes().await?.to_vec();
            // A rate-limited request never ran, so any method may be sent again.
            if status == 429 && i + 1 < attempts {
                if let Some(wait) = retry_after.filter(|w| *w <= MAX_RETRY_AFTER) {
                    last = Some(Error::Api(ApiError::from_response(status, &body)));
                    tokio::time::sleep(Duration::from_secs(wait)).await;
                    continue;
                }
            }
            if status >= 500 && repeatable && i + 1 < attempts {
                last = Some(Error::Api(ApiError::from_response(status, &body)));
                continue;
            }
            if status >= 300 {
                return Err(Error::Api(ApiError::from_response(status, &body)));
            }
            return Ok(Reply { content_type, body });
        }
        Err(last.expect("at least one attempt"))
    }
}

/// A 429 asking for a longer wait than this (seconds) is returned to the caller instead.
const MAX_RETRY_AFTER: u64 = 10;

/// The only POST endpoints where the server deduplicates on Idempotency-Key.
fn is_idempotent_path(path: &str) -> bool {
    let path = path.split('?').next().unwrap_or(path);
    matches!(
        path.trim_start_matches('/')
            .split('/')
            .collect::<Vec<_>>()
            .as_slice(),
        ["sms", "send" | "pattern" | "sos"]
            | ["project-sms", "send" | "pattern"]
            | ["email" | "number-banks", "send"]
            | ["botbuilder", "bots", _, "send" | "otp"]
            | ["video", "jobs"]
    )
}

fn encode_segment(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for b in s.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(b as char)
            }
            _ => out.push_str(&format!("%{b:02X}")),
        }
    }
    out
}

pub(crate) fn timeout_or_default(d: Option<Duration>) -> Duration {
    d.unwrap_or(Duration::from_secs(15))
}
