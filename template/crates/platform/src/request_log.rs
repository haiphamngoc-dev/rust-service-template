//! One log line per request, and the request id on every line logged meanwhile.

use std::time::Instant;

use axum::{extract::Request, http::HeaderValue, middleware::Next, response::Response};
use tracing::Instrument;

const REQUEST_ID: &str = "x-request-id";

/// Request ids from clients go into every log line. One with spaces or brackets
/// could imitate other lines, so it is dropped and a new one is generated.
pub(crate) async fn drop_unsafe_request_id(mut request: Request) -> Request {
    if !request.headers().get(REQUEST_ID).is_some_and(is_safe) {
        request.headers_mut().remove(REQUEST_ID);
    }
    request
}

fn is_safe(id: &HeaderValue) -> bool {
    let id = id.as_bytes();
    (1..=128).contains(&id.len())
        && id
            .iter()
            .all(|byte| byte.is_ascii_graphic() && !b"[]".contains(byte))
}

pub(crate) async fn log_requests(request: Request, next: Next) -> Response {
    let request_id = request
        .headers()
        .get(REQUEST_ID)
        .and_then(|value| value.to_str().ok())
        .unwrap_or_default();
    // Error level, so that no log filter can drop the request id.
    let span = tracing::error_span!("request", request_id);

    async move {
        let method = request.method().clone();
        // Path only: query strings may carry personal data.
        let path = request.uri().path().to_owned();
        let started = Instant::now();
        let response = next.run(request).await;
        let status = response.status();
        let millis = started.elapsed().as_millis();

        if status.is_server_error() {
            tracing::warn!(target: "http", "{method} {path} {} {millis}ms", status.as_u16());
        } else if !path.starts_with("/health/") {
            // Healthy probes arrive every few seconds and say nothing.
            tracing::info!(target: "http", "{method} {path} {} {millis}ms", status.as_u16());
        }
        response
    }
    .instrument(span)
    .await
}
