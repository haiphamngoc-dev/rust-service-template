//! What the outside can ask of this module.

use async_trait::async_trait;

use crate::domain::{Greeting, Name};

#[async_trait]
pub trait Greet: Send + Sync {
    async fn greet(&self, name: Name) -> Greeting;
}
