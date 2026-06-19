pub async fn create_comment(
    auth_user: AuthUser,
    Path(post_id): Path<i64>,
    State(state): State<AppState>,
    Json(input): Json<CreateCommentInput>,
) -> Result<(StatusCode, Json<CommentResponse>), AppError> {
    let comment = state.comments_service.create(
        post_id,
        input,
        auth_user.user_id,
    ).await?;
    Ok((StatusCode::CREATED, Json(CommentResponse::from(comment))))
}
