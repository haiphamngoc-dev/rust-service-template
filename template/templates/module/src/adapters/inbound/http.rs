//! Routes, request and response shapes. Handlers read the request, call an
//! inbound port and shape the response.

use axum::Router;

pub fn routes() -> Router {
    // Add routes here, e.g. `.route("/v1/example", get(list))`.
    Router::new()
}
