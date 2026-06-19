pub async fn create_post(
    State(state): State<AppState>,
    auth: AuthUser,
    Json(req): Json<CreatePostRequest>,
) -> Result<Json<Post>, AppError> {
    let post = state.post_service.create(&auth.user_id, req).await?;

    // 캐시 무효화 — 목록이 변경됐으니 전체 목록 캐시를 비움
    state.post_cache.invalidate_all();

    Ok(Json(post))
}
