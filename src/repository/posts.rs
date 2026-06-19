use std::time::Instant;

impl PostsRepository {
    #[instrument(skip(self))]
    pub async fn find_by_id(&self, id: i64) -> Result<Option<Post>, sqlx::Error> {
        let start = Instant::now();

        let result = sqlx::query_as!(
            Post,
            "SELECT * FROM posts WHERE id = $1",
            id
        )
        .fetch_optional(&self.pool)
        .await;

        crate::metrics::record_db_query_duration(
            "SELECT",
            "posts",
            start.elapsed().as_secs_f64(),
        );

        result
    }
}
