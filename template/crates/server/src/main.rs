use std::{net::SocketAddr, time::Duration};

use anyhow::Context;
use app::config::Config;
use platform::{env::Env, telemetry};
use tokio::{net::TcpListener, signal, sync::oneshot};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // Absent in production, where the platform sets the environment.
    if let Err(error) = dotenvy::dotenv()
        && !error.not_found()
    {
        return Err(error).context("reading .env");
    }
    let env = Env::process();
    let config = Config::from_env(&env)?;
    telemetry::init(&env)?;

    let listener = bind(config.listen_addr).await?;
    let metrics = bind(config.metrics_addr).await?;
    tracing::info!(
        addr = %listener.local_addr()?,
        metrics_addr = %metrics.local_addr()?,
        "listening"
    );

    // Runs until the process ends, so metrics stay available during shutdown.
    tokio::spawn(async { axum::serve(metrics, platform::metrics::router()).await });

    let (draining, drain_started) = oneshot::channel();
    let server = axum::serve(listener, app::build(config.request_timeout))
        .with_graceful_shutdown(async move {
            shutdown_signal(config.shutdown_delay).await;
            draining.send(()).ok();
        });
    // By then every handler has finished or timed out. What is left are clients
    // that never sent a whole request; waiting for them would get us killed.
    let drain_expired = async {
        drain_started.await.ok();
        tokio::time::sleep(config.request_timeout + Duration::from_secs(1)).await;
    };
    tokio::select! {
        result = server.into_future() => result?,
        () = drain_expired => tracing::warn!("closing connections that did not finish"),
    }
    tracing::info!("stopped");
    Ok(())
}

async fn bind(addr: SocketAddr) -> anyhow::Result<TcpListener> {
    TcpListener::bind(addr)
        .await
        .with_context(|| format!("binding {addr}"))
}

async fn shutdown_signal(delay: Duration) {
    let interrupt = async {
        if let Err(error) = signal::ctrl_c().await {
            tracing::error!(%error, "cannot listen for Ctrl-C");
            std::future::pending::<()>().await;
        }
    };
    #[cfg(unix)]
    let terminate = async {
        match signal::unix::signal(signal::unix::SignalKind::terminate()) {
            Ok(mut stream) => {
                stream.recv().await;
            }
            Err(error) => {
                tracing::error!(%error, "cannot listen for SIGTERM");
                std::future::pending::<()>().await;
            }
        }
    };
    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();

    tokio::select! {
        () = interrupt => {}
        () = terminate => {}
    }
    // Kubernetes keeps routing here briefly after SIGTERM; keep accepting meanwhile.
    tracing::info!(?delay, "stop requested");
    tokio::time::sleep(delay).await;
    tracing::info!("shutting down, draining in-flight requests");
}
