use axum::{
    middleware as axum_mw,
    routing::{get, post, patch, delete},
    Router,
};

use crate::state::AppState;

/// 인증 없이 접근 가능한 라우트
pub fn public_routes() -> Router<AppState> {
    Router::new()
        .route("/health", get(health::health_check))
        .route("/signup", post(auth::signup))
        .route("/login", post(auth::login))
        .route("/posts", get(posts::list_posts))
        .route("/posts/{id}", get(posts::get_post))
        .route("/posts/{id}/comments", get(comments::list_comments))
}

/// 인증이 필수인 라우트
pub fn protected_routes() -> Router<AppState> {
    Router::new()
        .route("/posts", post(posts::create_post))
        .route("/posts/{id}", patch(posts::update_post))
        .route("/posts/{id}", delete(posts::delete_post))
        .route("/posts/{id}/comments", post(comments::create_comment))
        .route("/me", get(auth::me))
}
