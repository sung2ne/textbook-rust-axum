use std::sync::Arc;

use axum::http::{Request, StatusCode};
use tower::ServiceExt;

use rustboard_api::repository::post::InMemoryPostRepository;
use rustboard_api::service::post::PostService;
use rustboard_api::state::AppState;
use rustboard_api::router::app_routes;

#[tokio::test]
async fn health_returns_200_without_db() {
    let repo = Arc::new(InMemoryPostRepository::new());
    let state = AppState {
        posts_service: Arc::new(PostService::new(repo)),
    };

    let app = app_routes().with_state(state);

    let response = app
        .oneshot(Request::get("/health").body(String::new()).unwrap())
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);
}
