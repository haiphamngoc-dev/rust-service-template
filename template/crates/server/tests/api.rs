//! The assembled application, over HTTP but without a socket.
#![allow(clippy::unwrap_used)]

use std::time::Duration;

use axum::{
    body::Body,
    http::{HeaderMap, Request, StatusCode, header},
};
use http_body_util::BodyExt;
use serde_json::{Value, json};
use tower::ServiceExt;

async fn send(method: &str, uri: &str) -> (StatusCode, HeaderMap, Value) {
    let app = app::build(Duration::from_secs(5));
    let request = Request::builder().method(method).uri(uri);
    let request = request.body(Body::empty()).unwrap();
    let (parts, body) = app.oneshot(request).await.unwrap().into_parts();
    let bytes = body.collect().await.unwrap().to_bytes();
    let body = serde_json::from_slice(&bytes).unwrap();
    (parts.status, parts.headers, body)
}

#[tokio::test]
async fn is_healthy() {
    for uri in ["/health/live", "/health/ready"] {
        let (status, headers, body) = send("GET", uri).await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(body, json!({"status": "ok"}));
        assert!(headers.contains_key("x-request-id"));
    }
}

#[tokio::test]
async fn errors_are_problem_details() {
    for (method, uri, expected) in [
        ("GET", "/nope", StatusCode::NOT_FOUND),
        ("POST", "/health/live", StatusCode::METHOD_NOT_ALLOWED),
    ] {
        let (status, headers, body) = send(method, uri).await;
        assert_eq!(status, expected, "{uri}");
        assert_eq!(headers[header::CONTENT_TYPE], "application/problem+json");
        assert_eq!(body["status"], expected.as_u16());
    }
}
