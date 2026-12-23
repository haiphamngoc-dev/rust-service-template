//! Tests of this module through HTTP, without any other module.
#![allow(clippy::unwrap_used)]

use axum::{
    body::Body,
    http::{Request, StatusCode},
};
use tower::ServiceExt;

#[tokio::test]
async fn starts_without_routes() {
    let request = Request::get("/v1/example").body(Body::empty()).unwrap();
    let response = example::routes().oneshot(request).await.unwrap();
    assert_eq!(response.status(), StatusCode::NOT_FOUND);
}
