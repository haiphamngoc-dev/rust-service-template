//! Hello world, laid out as a hexagon. Replace it with your first module.

mod adapters;
mod application;
mod domain;

use std::sync::Arc;

use axum::Router;

use adapters::{inbound::http, outbound::fixed_salutation::FixedSalutation};
use application::greet::GreetService;

/// Connects the adapters to the application and returns the module's routes.
pub fn routes() -> Router {
    let service = GreetService::new(Arc::new(FixedSalutation));
    http::routes(Arc::new(service))
}
