//! Puts the modules together. The only crate that knows all of them.
//!
//! `just new-module` adds a line above the `new-module` marker; keep it.

pub mod config;

use std::time::Duration;

use axum::Router;

pub fn build(request_timeout: Duration) -> Router {
    let modules = Router::new();
    let modules = modules.merge(greeting::routes());
    // new-module: routes
    platform::http::application(modules, request_timeout)
}
