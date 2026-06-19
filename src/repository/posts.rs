use tracing::instrument;

impl PostsRepository {
    #[instrument(skip(self))]
    pub async fn find_by_id(&self, id: i64) -> Result<Option<Post>, sqlx::Error> {
        // ...
    }

    #[instrument(skip(self, title, body), fields(table = "posts"))]
    pub async fn insert(&self, title: &str, body: &str) -> Result<Post, sqlx::Error> {
        // ...
    }
}
