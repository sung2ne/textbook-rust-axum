use axum::{extract::State, http::StatusCode, Json};

use crate::domain::post::{CreatePostInput, Post, ServiceError};
use crate::state::AppState;

pub async fn create_post(
    State(state): State<AppState>,
    Json(payload): Json<CreatePostInput>,
) -> Result<(StatusCode, Json<Post>), ServiceError> {
    let post = state.posts_service.create(payload).await?;
    Ok((StatusCode::CREATED, Json(post)))
}
