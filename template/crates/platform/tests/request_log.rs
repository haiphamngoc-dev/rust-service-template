#![allow(clippy::unwrap_used)]

use std::{
    io::{self, Write},
    sync::{Arc, Mutex},
    time::Duration,
};

use axum::{Router, body::Body, http::Request, routing::get};
use platform::{error::AppError, http::application};
use tower::ServiceExt;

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

/// Tests running beside this one can turn its log lines off, so it has its own file.
#[tokio::test]
async fn logs_each_request_once() {
    let buffer = Buffer::default();
    let writer = buffer.clone();
    let subscriber = tracing_subscriber::fmt()
        .with_ansi(false)
        .without_time()
        .with_writer(move || writer.clone())
        .finish();
    let _guard = tracing::subscriber::set_default(subscriber);

    let broken = || async { Err::<(), _>(AppError::from(anyhow::anyhow!("disk full"))) };
    let modules = Router::new()
        .route("/ok", get(|| async {}))
        .route("/slow", get(std::future::pending::<()>))
        .route("/broken", get(broken));
    let app = application(modules, Duration::from_millis(10));
    for uri in [
        "/ok?token=secret",
        "/health/live",
        "/nope",
        "/broken",
        "/slow",
    ] {
        let request = Request::get(uri).header("x-request-id", "req-1");
        let request = request.body(Body::empty()).unwrap();
        let response = app.clone().oneshot(request).await.unwrap();
        if response.status().is_server_error() {
            let content_type = &response.headers()["content-type"];
            assert_eq!(content_type, "application/problem+json", "{uri}");
        }
    }

    let log = String::from_utf8(buffer.0.lock().unwrap().clone()).unwrap();
    let lines: Vec<_> = log.lines().collect();
    let expected = [
        (" INFO", "http: GET /ok 200 "),
        (" INFO", "http: GET /nope 404 "),
        ("ERROR", "disk full"),
        (" WARN", "http: GET /broken 500 "),
        (" WARN", "http: GET /slow 503 "),
    ];
    assert_eq!(lines.len(), expected.len(), "{log}");
    for (line, (level, text)) in lines.iter().zip(expected) {
        assert!(line.starts_with(level) && line.contains(text), "{line}");
        assert!(line.contains(r#"request_id="req-1""#), "{line}");
    }
    assert!(!log.contains("secret"));
}
