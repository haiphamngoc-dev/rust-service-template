mod console;

use std::{
    backtrace::{Backtrace, BacktraceStatus},
    io::{IsTerminal, stdout},
    panic::{self, PanicHookInfo},
};

use anyhow::Context;
use jiff::tz::TimeZone;
use tracing_subscriber::{EnvFilter, fmt, layer::SubscriberExt, registry, util::SubscriberInitExt};

use crate::env::Env;
use console::{ConsolePattern, RequestIdLayer};

/// Starts logging to standard output, panics included. `RUST_LOG` sets the levels.
pub fn init(env: &Env) -> anyhow::Result<()> {
    let filter: EnvFilter = env.parse("RUST_LOG", "info")?;
    // Colors are for terminals; log collectors would store them as noise.
    let color = stdout().is_terminal() && std::env::var_os("NO_COLOR").is_none();
    // UTC unless asked otherwise, whatever the zone of the machine.
    let zone = match env.get("TZ") {
        Some(_) => TimeZone::try_system().context("invalid TZ")?,
        None => TimeZone::UTC,
    };
    registry()
        .with(filter)
        .with(RequestIdLayer)
        .with(
            fmt::layer()
                .with_ansi(color)
                .event_format(ConsolePattern { zone }),
        )
        .try_init()
        .context("initialising logging")?;
    panic::set_hook(Box::new(log_panic));
    Ok(())
}

/// One line like any other, with the request id. `RUST_BACKTRACE=1` adds the backtrace.
fn log_panic(info: &PanicHookInfo<'_>) {
    let cause = info.payload_as_str().unwrap_or("unknown");
    let location = info.location().map(ToString::to_string).unwrap_or_default();
    tracing::error!(target: "panic", cause, location, "panicked");
    let backtrace = Backtrace::capture();
    if backtrace.status() == BacktraceStatus::Captured {
        tracing::error!(target: "panic", "backtrace:\n{backtrace}");
    }
}
