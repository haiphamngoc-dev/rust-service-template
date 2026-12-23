use async_trait::async_trait;

use crate::application::ports::outbound::SalutationSource;

/// Stands where a database or another service would be.
pub struct FixedSalutation;

#[async_trait]
impl SalutationSource for FixedSalutation {
    async fn salutation(&self) -> String {
        "Hello".to_owned()
    }
}
