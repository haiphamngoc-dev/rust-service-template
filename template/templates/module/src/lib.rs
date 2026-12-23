//! TODO: describe what this module is responsible for.
//!
//! Only what is `pub` here can be used from outside. The module must not depend
//! on other modules; see `docs/architecture.md`.

mod adapters;
mod application;
mod domain;

use axum::Router;

/// Connects the adapters to the application and returns the module's routes.
pub fn routes() -> Router {
    adapters::inbound::http::routes()
}
