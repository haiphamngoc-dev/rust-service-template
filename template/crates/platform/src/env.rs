use std::{collections::HashMap, str::FromStr, time::Duration};

use anyhow::{Context, anyhow};

type Lookup = dyn Fn(&str) -> Option<String>;

/// Environment variables, replaceable in tests.
pub struct Env(Box<Lookup>);

impl Env {
    pub fn process() -> Self {
        Self(Box::new(|key| std::env::var(key).ok()))
    }

    pub fn fixed<const N: usize>(values: [(&str, &str); N]) -> Self {
        let values: HashMap<_, _> = values
            .map(|(key, value)| (key.to_owned(), value.to_owned()))
            .into();
        Self(Box::new(move |key| values.get(key).cloned()))
    }

    pub fn get(&self, key: &str) -> Option<String> {
        (self.0)(key).filter(|value| !value.is_empty())
    }

    pub fn required(&self, key: &str) -> anyhow::Result<String> {
        self.get(key).with_context(|| format!("{key} is required"))
    }

    pub fn parse<T>(&self, key: &str, default: &str) -> anyhow::Result<T>
    where
        T: FromStr,
        T::Err: std::fmt::Display,
    {
        self.get(key)
            .as_deref()
            .unwrap_or(default)
            .parse()
            .map_err(|error| anyhow!("invalid {key}: {error}"))
    }

    pub fn seconds(&self, key: &str, default: &str) -> anyhow::Result<Duration> {
        // `u32` keeps later date arithmetic far from overflow.
        self.parse::<u32>(key, default)
            .map(|value| Duration::from_secs(value.into()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn errors_name_the_variable() {
        let env = Env::fixed([("EMPTY", ""), ("N", "x")]);
        let message = env.required("EMPTY").unwrap_err().to_string();
        assert!(message.contains("EMPTY"));
        let message = env.seconds("N", "1").unwrap_err().to_string();
        assert!(message.contains('N'));
        assert_eq!(env.parse::<u8>("MISSING", "7").unwrap(), 7);
    }
}
