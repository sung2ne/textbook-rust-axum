use serde::Serialize;

#[derive(Debug, Serialize)]
pub struct PostListResponse {
    pub items: Vec<PostResponse>,
    pub next_cursor: Option<String>,
}

pub async fn list_posts(
    State(state): State<AppState>,
    Query(query): Query<ListQuery>,
) -> Result<Json<PostListResponse>, ServiceError> {
    let limit = query
        .limit
        .unwrap_or(DEFAULT_LIMIT)
        .clamp(1, MAX_LIMIT);
    let cursor = query.cursor.as_deref().and_then(parse_cursor);

    let posts = state.posts_service.list_recent(cursor, limit).await?;

    let next_cursor = posts
        .last()
        .map(|p| format_cursor(p.created_at, p.id));

    let items: Vec<PostResponse> = posts.into_iter().map(PostResponse::from).collect();
    Ok(Json(PostListResponse { items, next_cursor }))
}
