use std::sync::Arc;

use async_trait::async_trait;

use super::ports::{inbound::Greet, outbound::SalutationSource};
use crate::domain::{Greeting, Name};

pub struct GreetService {
    salutations: Arc<dyn SalutationSource>,
}

impl GreetService {
    pub fn new(salutations: Arc<dyn SalutationSource>) -> Self {
        Self { salutations }
    }
}

#[async_trait]
impl Greet for GreetService {
    async fn greet(&self, name: Name) -> Greeting {
        Greeting::new(&self.salutations.salutation().await, &name)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Vietnamese;

    #[async_trait]
    impl SalutationSource for Vietnamese {
        async fn salutation(&self) -> String {
            "Xin chào".to_owned()
        }
    }

    #[tokio::test]
    async fn uses_the_salutation_it_is_given() {
        let greeting = GreetService::new(Arc::new(Vietnamese))
            .greet(Name::default())
            .await;
        assert_eq!(greeting.message, "Xin chào, World!");
    }
}
