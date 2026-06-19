pub async fn update_post(
    auth_user: AuthUser,
    Path(id): Path<i64>,
    State(state): State<AppState>,
    Json(input): Json<UpdatePostInput>,
) -> Result<Json<PostResponse>, AppError> {
    let post = state.posts_service.update(
        id,
        input,
        auth_user.user_id,
        &auth_user.role,
    ).await?;

    Ok(Json(PostResponse::from(post)))
}

pub async fn delete_post(
    auth_user: AuthUser,
    Path(id): Path<i64>,
    State(state): State<AppState>,
) -> Result<StatusCode, AppError> {
    state.posts_service.delete(
        id,
        auth_user.user_id,
        &auth_user.role,
    ).await?;

    Ok(StatusCode::NO_CONTENT)
}
