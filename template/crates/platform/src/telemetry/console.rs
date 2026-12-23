//! Aligned, colored log lines for people:
//!
//! ```text
//! 2026-01-31T09:05:07.123Z  INFO 4242 --- [tokio-rt-worker] [req-1] server                                   : listening
//! ```
//!
//! Time (ISO 8601 with offset), level, process id, thread, request id, logger, message.

use std::{fmt, process, thread};

use jiff::{Timestamp, tz::TimeZone};
use tracing::{
    Event, Level, Subscriber,
    field::{Field, Visit},
    span::{Attributes, Id},
};
use tracing_subscriber::{
    Layer,
    fmt::{FmtContext, FormatEvent, FormatFields, format::Writer},
    layer::Context,
    registry::LookupSpan,
};

const FAINT: &str = "2";
const RED: &str = "31";
const GREEN: &str = "32";
const YELLOW: &str = "33";
const MAGENTA: &str = "35";
const CYAN: &str = "36";

const THREAD_WIDTH: usize = 15;
const LOGGER_WIDTH: usize = 40;
const LOGGER_ABBREVIATE_ABOVE: usize = 39;

pub struct ConsolePattern {
    pub zone: TimeZone,
}

impl<S, N> FormatEvent<S, N> for ConsolePattern
where
    S: Subscriber + for<'a> LookupSpan<'a>,
    N: for<'a> FormatFields<'a> + 'static,
{
    fn format_event(
        &self,
        ctx: &FmtContext<'_, S, N>,
        mut out: Writer<'_>,
        event: &Event<'_>,
    ) -> fmt::Result {
        let metadata = event.metadata();
        let level = *metadata.level();
        let level_color = match level {
            Level::ERROR => RED,
            Level::WARN => YELLOW,
            _ => GREEN,
        };
        let time = iso8601(Timestamp::now(), &self.zone);
        let thread = thread::current();
        let thread = last_chars(thread.name().unwrap_or_default(), THREAD_WIDTH);
        let request_id = ctx
            .event_scope()
            .into_iter()
            .flatten()
            .find_map(|span| span.extensions().get::<RequestId>().map(|id| id.0.clone()))
            .unwrap_or_default();
        let logger = abbreviate(metadata.target(), LOGGER_ABBREVIATE_ABOVE);
        let logger = last_chars(&logger, LOGGER_WIDTH);

        paint(&mut out, FAINT, format_args!("{time}"))?;
        paint(
            &mut out,
            level_color,
            format_args!(" {:>5}", level.as_str()),
        )?;
        paint(&mut out, MAGENTA, format_args!(" {}", process::id()))?;
        paint(&mut out, FAINT, format_args!(" ---"))?;
        paint(&mut out, FAINT, format_args!(" [{thread:>THREAD_WIDTH$}]"))?;
        paint(&mut out, YELLOW, format_args!(" [{request_id}]"))?;
        paint(&mut out, CYAN, format_args!(" {logger:<LOGGER_WIDTH$}"))?;
        paint(&mut out, FAINT, format_args!(" :"))?;
        out.write_char(' ')?;
        // The message, then any other fields as `key=value`.
        ctx.field_format().format_fields(out.by_ref(), event)?;
        writeln!(out)
    }
}

/// Remembers the `request_id` field of spans for [`ConsolePattern`].
pub struct RequestIdLayer;

struct RequestId(String);

impl<S: Subscriber + for<'a> LookupSpan<'a>> Layer<S> for RequestIdLayer {
    fn on_new_span(&self, attributes: &Attributes<'_>, id: &Id, ctx: Context<'_, S>) {
        struct Find(Option<String>);
        impl Visit for Find {
            fn record_str(&mut self, field: &Field, value: &str) {
                if field.name() == "request_id" {
                    self.0 = Some(value.to_owned());
                }
            }
            fn record_debug(&mut self, _: &Field, _: &dyn fmt::Debug) {}
        }

        let mut find = Find(None);
        attributes.record(&mut find);
        if let (Some(value), Some(span)) = (find.0, ctx.span(id)) {
            span.extensions_mut().insert(RequestId(value));
        }
    }
}

/// `2026-01-31T09:05:07.123Z`, or with an offset such as `+07:00`.
fn iso8601(time: Timestamp, zone: &TimeZone) -> String {
    let time = time.to_zoned_datetime(zone.clone());
    if time.offset().is_zero() {
        time.strftime("%Y-%m-%dT%H:%M:%S%.3fZ").to_string()
    } else {
        time.strftime("%Y-%m-%dT%H:%M:%S%.3f%:z").to_string()
    }
}

fn paint(out: &mut Writer<'_>, color: &str, text: fmt::Arguments<'_>) -> fmt::Result {
    if out.has_ansi_escapes() {
        write!(out, "\x1b[{color}m{text}\x1b[0m")
    } else {
        out.write_fmt(text)
    }
}

/// Shortens leading segments to one letter until the name fits:
/// `invoices::adapters::outbound::postgres` becomes `i::a::outbound::postgres`.
fn abbreviate(target: &str, max: usize) -> String {
    let mut segments: Vec<&str> = target.split("::").collect();
    let mut length = target.chars().count();
    let shortenable = segments.len() - 1;
    for segment in &mut segments[..shortenable] {
        if length <= max {
            break;
        }
        let first = segment.chars().next().map_or(0, char::len_utf8);
        length -= segment[first..].chars().count();
        *segment = &segment[..first];
    }
    segments.join("::")
}

/// Cuts from the left, because the end of a name says the most.
fn last_chars(text: &str, max: usize) -> &str {
    let extra = text.chars().count().saturating_sub(max);
    text.char_indices()
        .nth(extra)
        .map_or("", |(start, _)| &text[start..])
}

#[cfg(test)]
mod tests {
    use std::{
        io::{self, Write},
        sync::{Arc, Mutex},
    };

    use tracing_subscriber::{fmt::layer, layer::SubscriberExt, registry};

    use super::*;

    #[derive(Clone, Default)]
    struct Buffer(Arc<Mutex<Vec<u8>>>);

    impl Write for Buffer {
        fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
            self.0.lock().unwrap().write(bytes)
        }
        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }

    fn capture(ansi: bool, log: impl FnOnce() + Send) -> String {
        let buffer = Buffer::default();
        let writer = buffer.clone();
        let subscriber = registry().with(RequestIdLayer).with(
            layer()
                .with_ansi(ansi)
                .with_writer(move || writer.clone())
                .event_format(ConsolePattern {
                    zone: TimeZone::UTC,
                }),
        );
        // A named thread, so the thread column is known.
        thread::scope(|scope| {
            let run = || tracing::subscriber::with_default(subscriber, log);
            let builder = thread::Builder::new().name("main".into());
            builder.spawn_scoped(scope, run).unwrap().join().unwrap();
        });
        let bytes = buffer.0.lock().unwrap().clone();
        String::from_utf8(bytes).unwrap()
    }

    #[test]
    fn follows_the_pattern() {
        let output = capture(false, || {
            tracing::info!(target: "server", port = 8080, "listening");
            let _span = tracing::info_span!("request", request_id = "req-1").entered();
            let _inner = tracing::info_span!("inner").entered();
            tracing::error!(target: "a::b", "failed");
        });
        let lines: Vec<_> = output.lines().collect();
        let pid = process::id();
        // The first 24 characters are the time.
        assert_eq!(
            lines[0][24..],
            format!(
                "  INFO {pid} --- [           main] [] {:<40} : listening port=8080",
                "server"
            )
        );
        assert_eq!(
            lines[1][24..],
            format!(
                " ERROR {pid} --- [           main] [req-1] {:<40} : failed",
                "a::b"
            )
        );
        let time = &lines[0][..24];
        assert!(
            time.ends_with('Z') && time.parse::<Timestamp>().is_ok(),
            "{time}"
        );
    }

    #[test]
    fn times_carry_their_offset() {
        let time: Timestamp = "2026-01-31T20:05:07Z".parse().unwrap();
        assert_eq!(iso8601(time, &TimeZone::UTC), "2026-01-31T20:05:07.000Z");
        let hanoi = TimeZone::fixed(jiff::tz::offset(7));
        assert_eq!(iso8601(time, &hanoi), "2026-02-01T03:05:07.000+07:00");
    }

    #[test]
    fn colors_only_when_asked() {
        let log = || tracing::warn!("careful");
        assert!(!capture(false, log).contains('\x1b'));
        let colored = capture(true, log);
        assert!(colored.contains("\x1b[33m  WARN\x1b[0m"), "{colored:?}");
        assert!(colored.contains("\x1b[33m []\x1b[0m"), "{colored:?}");
    }

    #[test]
    fn long_names_are_shortened_from_the_left() {
        assert_eq!(abbreviate("a::b", 39), "a::b");
        assert_eq!(
            abbreviate("invoices::adapters::outbound::postgres::queries", 39),
            "i::a::outbound::postgres::queries"
        );
        assert_eq!(abbreviate("abcdef", 3), "abcdef");
        assert_eq!(last_chars("tokio-runtime-worker", 15), "-runtime-worker");
        assert_eq!(last_chars("main", 15), "main");
        assert_eq!(last_chars("", 15), "");
    }
}
