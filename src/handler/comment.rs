pub async fn create_comment(
    State(state): State<AppState>,
    Path(post_id): Path<i64>,
    auth_user: AuthUser,
    Json(input): Json<CreateCommentInput>,
) -> Result<(StatusCode, Json<CommentResponse>), AppError> {
    let comment = state
        .comments_service
        .create(post_id, input, &auth_user.name)
        .await?;
    Ok((StatusCode::CREATED, Json(CommentResponse::from(comment))))
}
