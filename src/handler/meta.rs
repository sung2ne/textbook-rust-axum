use axum::{extract::State, Json};
use serde::Serialize;

use crate::state::AppState;

const VERSION: &str = env!("CARGO_PKG_VERSION");

#[derive(Serialize)]
pub struct VersionResponse<'a> {
    service: &'a str,
    version: &'static str,
}

pub async fn version(State(state): State<AppState>) -> Json<VersionResponse<'static>> {
    // service_name을 &'static str로 유지하기 위해 여기선 보여주기용으로 &str를 그대로 쓴다.
    // 실무에서는 Arc<Config>의 service_name을 그대로 참조하면 라이프타임이 번거로워지므로
    // String을 복제하거나 Cow로 감싸는 선택이 있다.
    Json(VersionResponse {
        service: Box::leak(state.config.service_name.clone().into_boxed_str()),
        version: VERSION,
    })
}
