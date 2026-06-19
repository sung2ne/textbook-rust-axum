use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
pub struct Claims {
    pub sub: String,       // 사용자 ID (문자열)
    pub email: String,
    pub role: String,
    pub exp: i64,          // 만료 시각 (Unix timestamp)
}
