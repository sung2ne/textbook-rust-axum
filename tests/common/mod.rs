use axum::Router;
use rustboard_api::state::AppState;
use rustboard_api::repository::post::InMemoryPostRepository;
use rustboard_api::repository::user::InMemoryUserRepository;
use std::sync::Arc;

pub fn test_app() -> Router {
    let state = AppState::new_for_test(
        Arc::new(InMemoryPostRepository::new()),
        Arc::new(InMemoryUserRepository::new()),
    );
    rustboard_api::routes::create_router(state)
}
