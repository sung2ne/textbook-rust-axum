#[derive(Debug, thiserror::Error)]
pub enum AppError {
    // ... 기존 변형들 ...
    #[error("이미 존재하는 리소스입니다")]
    Conflict,
}
