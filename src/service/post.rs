impl PostService {
    pub async fn list_recent(
        &self,
        cursor: Option<(DateTime<Utc>, i64)>,
        limit: i32,
    ) -> Result<Vec<Post>, ServiceError> {
        self.repo
            .list(cursor, limit)
            .await
            .map_err(|_| ServiceError::Internal)
    }
}
