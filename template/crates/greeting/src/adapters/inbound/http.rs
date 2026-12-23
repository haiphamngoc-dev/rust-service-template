use std::sync::Arc;

use axum::{Json, Router, extract::State, routing::get};
use platform::{error::AppError, extract::Query};
use serde::{Deserialize, Serialize};

use crate::{
    application::ports::inbound::Greet,
    domain::{InvalidName, Name},
};

pub fn routes(service: Arc<dyn Greet>) -> Router {
    Router::new()
        .route("/v1/greeting", get(greeting))
        .with_state(service)
}

#[derive(Deserialize)]
struct GreetingQuery {
    name: Option<String>,
}

#[derive(Serialize)]
struct GreetingResponse {
    message: String,
}

async fn greeting(
    State(service): State<Arc<dyn Greet>>,
    Query(query): Query<GreetingQuery>,
) -> Result<Json<GreetingResponse>, AppError> {
    let name = match query.name {
        Some(raw) => Name::parse(&raw)?,
        None => Name::default(),
    };
    let greeting = service.greet(name).await;
    Ok(Json(GreetingResponse {
        message: greeting.message,
    }))
}

/// Domain errors become HTTP errors here, so the domain knows nothing of HTTP.
impl From<InvalidName> for AppError {
    fn from(_: InvalidName) -> Self {
        Self::Invalid(format!("name must be 1 to {} characters", Name::MAX_CHARS))
    }
}
