#![allow(clippy::unwrap_used)]

use std::time::Duration;

use axum::{
    body::Body,
    http::{Request, StatusCode, header},
};
use http_body_util::BodyExt;
use tower::ServiceExt;

/// Metrics are global to the process, so this file has a single test.
#[tokio::test]
async fn exposes_request_metrics() {
    let app = app::build(Duration::from_secs(5));
    let send = async |method: &str, uri: &str| {
        let request = Request::builder().method(method).uri(uri);
        let request = request.body(Body::empty()).unwrap();
        app.clone().oneshot(request).await.unwrap()
    };
    send("GET", "/health/live").await;
    send("GET", "/health/live").await;
    send("GET", "/random-path").await;
    send("INVENTED", "/health/live").await;

    let request = Request::get("/metrics").body(Body::empty()).unwrap();
    let response = platform::metrics::router().oneshot(request).await.unwrap();
    let content_type = response.headers()[header::CONTENT_TYPE].to_str().unwrap();
    assert!(content_type.starts_with("text/plain; version=0.0.4"));
    let bytes = response.into_body().collect().await.unwrap().to_bytes();
    let text = std::str::from_utf8(&bytes).unwrap();

    for line in [
        r#"{method="GET",route="/health/live",status="200"} 2"#,
        r#"{method="GET",route="unknown",status="404"} 1"#,
        r#"{method="OTHER",route="/health/live",status="405"} 1"#,
    ] {
        let line = format!("http_request_duration_seconds_count{line}");
        assert!(text.contains(&line), "missing {line} in\n{text}");
    }
    assert!(!text.contains("random-path") && !text.contains("INVENTED"));

    // The public port must not serve metrics.
    let public = send("GET", "/metrics").await;
    assert_eq!(public.status(), StatusCode::NOT_FOUND);

    #[cfg(target_os = "linux")]
    assert!(text.contains("process_resident_memory_bytes "));
}
