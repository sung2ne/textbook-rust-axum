use axum::{
    extract::{Request, State},
    middleware::Next,
    response::Response,
};

use crate::auth::extractor::AuthUser;
use crate::state::AppState;

pub async fn require_auth(
    auth_user: AuthUser,
    req: Request,
    next: Next,
) -> Response {
    // AuthUser 추출이 성공했으므로 인증 완료
    // auth_user를 extensions에 넣어서 핸들러에서도 접근 가능
    let mut req = req;
    req.extensions_mut().insert(auth_user);
    next.run(req).await
}
