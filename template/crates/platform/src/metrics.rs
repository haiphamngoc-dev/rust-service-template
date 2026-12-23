//! Prometheus metrics, served at `/metrics` on a port of their own, so that
//! exposing the API never exposes them.
//!
//! HTTP requests are measured here; process metrics (CPU, memory, open files)
//! come with the library. To add one of your own in a module, depend on
//! `prometheus` and write:
//!
//! ```ignore
//! #[expect(clippy::expect_used, reason = "fixed name")]
//! static CREATED: LazyLock<IntCounter> = LazyLock::new(|| {
//!     register_int_counter!("invoices_created_total", "Invoices created").expect("valid metric")
//! });
//! CREATED.inc();
//! ```
//!
//! Never use ids, names or raw paths as labels: each value is a new time series.

use std::{sync::LazyLock, time::Instant};

use anyhow::Context;
use axum::{
    Router,
    extract::{MatchedPath, Request},
    http::{Method, header},
    middleware::Next,
    response::{IntoResponse, Response},
    routing::get,
};
use prometheus::{HistogramVec, TextEncoder, register_histogram_vec};

use crate::error::AppError;

#[expect(
    clippy::expect_used,
    reason = "fixed name and labels, covered by tests"
)]
static REQUESTS: LazyLock<HistogramVec> = LazyLock::new(|| {
    register_histogram_vec!(
        "http_request_duration_seconds",
        "Time taken to handle HTTP requests",
        &["method", "route", "status"]
    )
    .expect("a valid metric")
});

pub(crate) async fn measure(request: Request, next: Next) -> Response {
    let method = method_label(request.method());
    // The route, e.g. `/v1/users/{id}`, not the path the client sent.
    let route = request.extensions().get::<MatchedPath>().cloned();
    let started = Instant::now();
    let response = next.run(request).await;
    let route = route.as_ref().map_or("unknown", MatchedPath::as_str);
    let status = response.status();
    REQUESTS
        .with_label_values(&[method, route, status.as_str()])
        .observe(started.elapsed().as_secs_f64());
    response
}

/// Serve this on the metrics port only.
pub fn router() -> Router {
    Router::new()
        .route("/metrics", get(prometheus))
        .fallback(|| async { AppError::NotFound("route") })
}

async fn prometheus() -> Result<impl IntoResponse, AppError> {
    let body = TextEncoder::new()
        .encode_to_string(&prometheus::gather())
        .context("encoding metrics")?;
    Ok(([(header::CONTENT_TYPE, prometheus::TEXT_FORMAT)], body))
}

/// Clients can invent methods; those must not create new time series.
fn method_label(method: &Method) -> &'static str {
    match *method {
        Method::GET => "GET",
        Method::HEAD => "HEAD",
        Method::POST => "POST",
        Method::PUT => "PUT",
        Method::PATCH => "PATCH",
        Method::DELETE => "DELETE",
        Method::OPTIONS => "OPTIONS",
        _ => "OTHER",
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use axum::body::Body;
    use tower::ServiceExt;

    use super::*;

    #[tokio::test]
    async fn counts_timeouts_and_panics() {
        async fn panics() {
            panic!("on purpose");
        }
        let modules = Router::new()
            .route("/slow", get(std::future::pending::<()>))
            .route("/panics", get(panics));
        let app = crate::http::application(modules, Duration::from_millis(10));
        for (route, status) in [("/slow", "503"), ("/panics", "500")] {
            let request = Request::get(route).body(Body::empty()).unwrap();
            let response = app.clone().oneshot(request).await.unwrap();
            assert_eq!(response.status().as_str(), status);
            let series = REQUESTS.with_label_values(&["GET", route, status]);
            assert_eq!(series.get_sample_count(), 1);
        }
    }
}
