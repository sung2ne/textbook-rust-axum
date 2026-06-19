use axum::{extract::Request, middleware::Next, response::Response};
use std::time::Instant;

pub async fn measure_request_time(req: Request, next: Next) -> Response {
    let method = req.method().clone();
    let uri = req.uri().clone();
    let start = Instant::now();

    let response = next.run(req).await;

    let elapsed = start.elapsed();
    tracing::info!(
        method = %method,
        uri = %uri,
        status = %response.status().as_u16(),
        elapsed_ms = %elapsed.as_millis(),
        "요청 처리 완료",
    );

    response
}
