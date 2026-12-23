//! What this module needs from the outside: storage, other services, clocks.

use async_trait::async_trait;

#[async_trait]
pub trait SalutationSource: Send + Sync {
    async fn salutation(&self) -> String;
}
