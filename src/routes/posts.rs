pub async fn delete_post(
    State(state): State<AppState>,
    Path(id): Path<i64>,
) -> Result<StatusCode, ServiceError> {
    state.posts_service.delete(id).await?;
    Ok(StatusCode::NO_CONTENT)
}
