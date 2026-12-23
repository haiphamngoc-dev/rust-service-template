use std::{any::Any, time::Duration};

use axum::{
    Json, Router,
    extract::{Request, State},
    http::StatusCode,
    middleware::{self, Next},
    response::Response,
    routing::get,
};
use serde_json::{Value, json};
use tower::ServiceBuilder;
use tower_http::{
    ServiceBuilderExt, catch_panic::CatchPanicLayer, request_id::MakeRequestUuid,
};

use crate::{
    error::{AppError, problem},
    metrics,
    request_log::{drop_unsafe_request_id, log_requests},
};

/// Adds health checks and the middleware every service needs.
pub fn application(modules: Router, request_timeout: Duration) -> Router {
    // First layer listed is the outermost.
    let layers = ServiceBuilder::new()
        .layer(middleware::map_request(drop_unsafe_request_id))
        .set_x_request_id(MakeRequestUuid)
        .layer(middleware::from_fn(log_requests))
        .propagate_x_request_id()
        // Outside the next two, so that timeouts and panics are counted.
        .layer(middleware::from_fn(metrics::measure))
        .layer(middleware::from_fn_with_state(request_timeout, time_limit))
        .layer(CatchPanicLayer::custom(on_panic));

    Router::new()
        .route("/health/live", get(live))
        .route("/health/ready", get(ready))
        .merge(modules)
        .fallback(|| async { AppError::NotFound("route") })
        // Covers the routes added above, so it has to come after them.
        .method_not_allowed_fallback(|| async {
            problem(
                StatusCode::METHOD_NOT_ALLOWED,
                "method not allowed for this route",
            )
        })
        .layer(layers)
}

/// The process works. Never check dependencies here: a failure restarts the pod.
async fn live() -> Json<Value> {
    Json(json!({"status": "ok"}))
}

/// Ready for traffic. Once there is a database, check it here and answer 503
/// when it cannot be reached.
async fn ready() -> Json<Value> {
    Json(json!({"status": "ok"}))
}

async fn time_limit(State(limit): State<Duration>, request: Request, next: Next) -> Response {
    tokio::time::timeout(limit, next.run(request))
        .await
        .unwrap_or_else(|_| {
            problem(
                StatusCode::SERVICE_UNAVAILABLE,
                "the request took too long to handle",
            )
        })
}

/// The cause is logged by the panic hook, see `telemetry`.
fn on_panic(_: Box<dyn Any + Send + 'static>) -> Response {
    problem(
        StatusCode::INTERNAL_SERVER_ERROR,
        "an internal error occurred",
    )
}
