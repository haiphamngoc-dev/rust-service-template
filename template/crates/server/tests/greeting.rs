#![allow(clippy::unwrap_used)]

use std::time::Duration;

use axum::{
    body::Body,
    http::{Request, StatusCode},
};
use http_body_util::BodyExt;
use serde_json::Value;
use tower::ServiceExt;

#[tokio::test]
async fn greets() {
    for (uri, expected, field, value) in [
        ("/v1/greeting", StatusCode::OK, "message", "Hello, World!"),
        (
            "/v1/greeting?name=Lan",
            StatusCode::OK,
            "message",
            "Hello, Lan!",
        ),
        (
            "/v1/greeting?name=",
            StatusCode::UNPROCESSABLE_ENTITY,
            "title",
            "Unprocessable Entity",
        ),
        (
            "/v1/greeting?name=a&name=b",
            StatusCode::BAD_REQUEST,
            "title",
            "Bad Request",
        ),
    ] {
        let request = Request::get(uri).body(Body::empty()).unwrap();
        let response = app::build(Duration::from_secs(5)).oneshot(request);
        let response = response.await.unwrap();
        assert_eq!(response.status(), expected, "{uri}");
        let bytes = response.into_body().collect().await.unwrap().to_bytes();
        let body: Value = serde_json::from_slice(&bytes).unwrap();
        assert_eq!(body[field], value, "{uri}");
    }
}
