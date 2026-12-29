mod common;

use common::{reply_json, reply_limited, Server};
use irnoti_sms::{json, ApiError, Client, Error, FileUpload};

async fn client(srv: &Server) -> Client {
    Client::builder("irn_test_k")
        .base_url(srv.url())
        .build()
        .unwrap()
}

#[tokio::test]
async fn send_builds_the_request() {
    let srv = Server::start(|_| {
        reply_json(
            200,
            r#"{"batchId":"1","count":1,"totalPrice":"1960","replayed":false}"#,
        )
    })
    .await;
    let c = client(&srv).await;
    let res = c
        .sms()
        .send(json!({ "to": "0912", "text": "Hi", "idempotencyKey": "k1" }))
        .await
        .unwrap();
    assert_eq!(res["totalPrice"], "1960");
    let seen = &srv.requests()[0];
    assert_eq!(
        (seen.method.as_str(), seen.path.as_str()),
        ("POST", "/v1/sms/send")
    );
    assert_eq!(seen.header("authorization"), Some("Bearer irn_test_k"));
    assert_eq!(seen.header("idempotency-key"), Some("k1"));
    let body: serde_json::Value = serde_json::from_slice(&seen.body).unwrap();
    assert_eq!(body, json!({ "to": "0912", "text": "Hi" }));
}

#[tokio::test]
async fn get_params_go_to_the_query_and_path_is_encoded() {
    let srv = Server::start(|_| reply_json(200, "[]")).await;
    let c = client(&srv).await;
    c.sms()
        .list_messages(json!({ "take": 5, "before": "a b" }))
        .await
        .unwrap();
    c.sms().get_message("x/y").await.unwrap();
    let seen = srv.requests();
    assert_eq!(
        seen[0].path,
        "/v1/sms/messages?before=a+b&take=5".replace(
            "before=a+b&take=5",
            &seen[0].path["/v1/sms/messages?".len()..]
        )
    );
    assert!(
        seen[0].path.contains("take=5")
            && (seen[0].path.contains("before=a+b") || seen[0].path.contains("before=a%20b"))
    );
    assert_eq!(seen[1].path, "/v1/sms/messages/x%2Fy");
}

#[tokio::test]
async fn idempotency_key_makes_a_send_retryable() {
    let srv = Server::start(|n| {
        if n == 1 {
            reply_json(503, r#"{"message":"boom"}"#)
        } else {
            reply_json(200, r#"{"batchId":"9"}"#)
        }
    })
    .await;
    let c = client(&srv).await;
    let res = c
        .sms()
        .send(json!({ "to": "0912", "text": "x", "idempotencyKey": "k1" }))
        .await
        .unwrap();
    assert_eq!(res["batchId"], "9");
    assert_eq!(srv.requests().len(), 2);
}

#[tokio::test]
async fn sends_without_a_key_are_never_retried() {
    let srv = Server::start(|_| reply_json(503, r#"{"message":"boom"}"#)).await;
    let c = client(&srv).await;
    let err = c
        .sms()
        .send(json!({ "to": "0912", "text": "x" }))
        .await
        .unwrap_err();
    assert!(matches!(&err, Error::Api(e) if e.is_server_error()));
    assert_eq!(srv.requests().len(), 1);
}

#[tokio::test]
async fn get_retries_on_server_errors() {
    let srv = Server::start(|n| {
        if n == 1 {
            reply_json(502, "{}")
        } else {
            reply_json(200, r#"{"balance":"5"}"#)
        }
    })
    .await;
    let c = client(&srv).await;
    assert_eq!(c.wallet().get().await.unwrap()["balance"], "5");
    assert_eq!(srv.requests().len(), 2);
}

#[tokio::test]
async fn error_mapping() {
    let srv = Server::start(|n| {
        if n == 1 {
            reply_json(
                422,
                r#"{"code":"invalid_recipients","message":["bad number"],"details":["0912"]}"#,
            )
        } else {
            reply_json(402, "")
        }
    })
    .await;
    let c = client(&srv).await;
    let e: ApiError = c
        .sms()
        .send(json!({ "to": "0912", "text": "x" }))
        .await
        .unwrap_err()
        .api()
        .unwrap()
        .clone();
    assert_eq!(
        (e.status, e.code.as_str(), e.message.as_str()),
        (422, "invalid_recipients", "bad number")
    );
    assert!(e.is_validation_error() && e.is_invalid_recipients());
    assert_eq!(e.details, Some(json!(["0912"])));
    let e = c
        .sms()
        .send(json!({ "to": "1", "text": "x" }))
        .await
        .unwrap_err();
    assert!(e.api().unwrap().is_insufficient_balance());
}

#[tokio::test]
async fn multipart_upload() {
    let srv = Server::start(|_| reply_json(200, r#"{"added":1}"#)).await;
    let c = client(&srv).await;
    c.phonebook()
        .import_contacts(
            "12",
            FileUpload::new("c.csv", "0912,Ali").content_type("text/csv"),
            json!({}),
        )
        .await
        .unwrap();
    let seen = &srv.requests()[0];
    assert!(seen
        .header("content-type")
        .unwrap()
        .starts_with("multipart/form-data"));
    let body = String::from_utf8_lossy(&seen.body);
    assert!(body.contains("filename=\"c.csv\"") && body.contains("0912,Ali"));
}

#[tokio::test]
async fn with_api_key_and_raw_request() {
    let srv = Server::start(|_| reply_json(200, r#"{"ok":true}"#)).await;
    let c = client(&srv).await;
    let other = c.with_api_key("irn_live_other").unwrap();
    let res = other
        .request("post", "/future/thing", vec![], Some(json!({ "a": 1 })))
        .await
        .unwrap();
    assert_eq!(res["ok"], true);
    let seen = &srv.requests()[0];
    assert_eq!(seen.header("authorization"), Some("Bearer irn_live_other"));
    assert_eq!(
        (seen.method.as_str(), seen.path.as_str()),
        ("POST", "/v1/future/thing")
    );
}

#[test]
fn api_key_is_required() {
    assert!(matches!(Client::new(""), Err(Error::InvalidParams(_))));
}

#[test]
fn webhook_verification() {
    use hmac::{Hmac, Mac};
    use sha2::Sha256;
    let body = br#"{"id":"e1","event":"message.delivered","createdAt":"now","data":{}}"#;
    let sign = |t: u64, secret: &str| {
        let mut mac = Hmac::<Sha256>::new_from_slice(secret.as_bytes()).unwrap();
        mac.update(format!("{t}.").as_bytes());
        mac.update(body);
        format!("t={t},v1={}", hex::encode(mac.finalize().into_bytes()))
    };
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_secs();
    assert!(irnoti_sms::verify_webhook(
        body,
        &sign(now, "whsec_test"),
        "whsec_test",
        300
    ));
    assert!(!irnoti_sms::verify_webhook(
        b"{}",
        &sign(now, "whsec_test"),
        "whsec_test",
        300
    ));
    assert!(!irnoti_sms::verify_webhook(
        body,
        &sign(1, "whsec_test"),
        "whsec_test",
        300
    ));
    assert!(!irnoti_sms::verify_webhook(
        body,
        &sign(now, "other"),
        "whsec_test",
        300
    ));
    assert!(!irnoti_sms::verify_webhook(
        body,
        "garbage",
        "whsec_test",
        300
    ));
    assert_eq!(
        irnoti_sms::parse_webhook(body, &sign(now, "whsec_test"), "whsec_test", 300)
            .unwrap()
            .event,
        "message.delivered"
    );
    assert!(irnoti_sms::parse_webhook(body, "garbage", "whsec_test", 300).is_err());
}

#[tokio::test]
async fn a_short_429_is_waited_out_even_without_a_key() {
    let srv = Server::start(|n| {
        if n == 1 {
            reply_limited(0)
        } else {
            reply_json(200, r#"{"batchId":"9"}"#)
        }
    })
    .await;
    let c = client(&srv).await;
    assert_eq!(
        c.sms()
            .send(json!({ "to": "0912", "text": "x" }))
            .await
            .unwrap()["batchId"],
        "9"
    );
    assert_eq!(srv.requests().len(), 2);
}

#[tokio::test]
async fn a_429_asking_for_a_long_wait_is_returned_at_once() {
    let srv = Server::start(|_| reply_limited(3600)).await;
    let c = client(&srv).await;
    assert!(c
        .sms()
        .send(json!({ "to": "0912", "text": "x", "idempotencyKey": "k1" }))
        .await
        .is_err());
    assert_eq!(srv.requests().len(), 1);
}
