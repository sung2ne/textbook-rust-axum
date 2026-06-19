#[derive(Debug, thiserror::Error)]
pub enum AppError {
    // ... 기존 변형들 ...
    #[error("동시 연결 수 초과")]
    TooManyConnections,
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        match self {
            // ... 기존 매핑 ...
            Self::TooManyConnections => (
                StatusCode::SERVICE_UNAVAILABLE,
                Json(json!({"error": "서버 연결 수 초과. 잠시 후 재시도해주세요."})),
            ).into_response(),
        }
    }
}
