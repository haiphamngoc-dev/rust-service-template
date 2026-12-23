use std::{net::SocketAddr, time::Duration};

use platform::env::Env;

pub struct Config {
    pub listen_addr: SocketAddr,
    /// Reachable by Prometheus only.
    pub metrics_addr: SocketAddr,
    pub request_timeout: Duration,
    pub shutdown_delay: Duration,
}

impl Config {
    pub fn from_env(env: &Env) -> anyhow::Result<Self> {
        Ok(Self {
            listen_addr: env.parse("LISTEN_ADDR", "127.0.0.1:8080")?,
            metrics_addr: env.parse("METRICS_ADDR", "127.0.0.1:9090")?,
            request_timeout: env.seconds("REQUEST_TIMEOUT_SECS", "10")?,
            shutdown_delay: env.seconds("SHUTDOWN_DELAY_SECS", "0")?,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn needs_no_variables_and_rejects_bad_ones() {
        let config = Config::from_env(&Env::fixed([])).unwrap();
        // Local runs must not be reachable from the network.
        assert!(config.listen_addr.ip().is_loopback());
        assert!(config.metrics_addr.ip().is_loopback());
        assert!(Config::from_env(&Env::fixed([("LISTEN_ADDR", "8080")])).is_err());
    }
}
