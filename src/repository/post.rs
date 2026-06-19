#[async_trait]
pub trait PostRepository {
    // ... insert, find_by_id, update, delete ...
    async fn list(
        &self,
        cursor: Option<(DateTime<Utc>, i64)>,
        limit: i32,
    ) -> Result<Vec<Post>, RepositoryError>;
}
