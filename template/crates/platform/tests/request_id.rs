#![allow(clippy::unwrap_used)]

use std::time::Duration;

use axum::{Router, body::Body, http::Request};
use platform::http::application;
use tower::ServiceExt;

#[tokio::test]
async fn replaces_request_ids_that_could_forge_log_lines() {
    let long = "x".repeat(129);
    for (id, kept) in [
        ("f3b0c442-98fc-4c14#7", true),
        ("a] http : GET /admin 200 [b", false),
        (long.as_str(), false),
        ("", false),
    ] {
        let app = application(Router::new(), Duration::from_secs(5));
        let request = Request::get("/health/live").header("x-request-id", id);
        let request = request.body(Body::empty()).unwrap();
        let response = app.oneshot(request).await.unwrap();
        let returned = response.headers()["x-request-id"].to_str().unwrap();
        assert!(!returned.is_empty());
        assert_eq!(returned == id, kept, "{id}");
    }
}
