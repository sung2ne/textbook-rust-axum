use axum::{
    extract::{Path, State},
    http::StatusCode,
    Json,
};

use crate::domain::comment::{CreateCommentInput, CommentResponse};
use crate::domain::post::ServiceError;
use crate::state::AppState;

pub async fn create_comment(
    State(state): State<AppState>,
    Path(post_id): Path<i64>,
    Json(input): Json<CreateCommentInput>,
) -> Result<(StatusCode, Json<CommentResponse>), ServiceError> {
    let comment = state
        .comments_service
        .create(post_id, input)
        .await?;
    Ok((StatusCode::CREATED, Json(CommentResponse::from(comment))))
}

pub async fn list_comments(
    State(state): State<AppState>,
    Path(post_id): Path<i64>,
) -> Result<Json<Vec<CommentResponse>>, ServiceError> {
    let comments = state
        .comments_service
        .list_by_post(post_id)
        .await?;
    let body: Vec<CommentResponse> = comments.into_iter().map(CommentResponse::from).collect();
    Ok(Json(body))
}
