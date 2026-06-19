use tracing::instrument;

impl PostsService {
    #[instrument(skip(self))]
    pub async fn get_by_id(&self, id: i64) -> Result<Post, ServiceError> {
        // ...
    }

    #[instrument(skip(self, input), fields(title = %input.title))]
    pub async fn create(&self, input: CreatePostInput) -> Result<Post, ServiceError> {
        // ...
    }

    #[instrument(skip(self, input))]
    pub async fn update(&self, id: i64, input: UpdatePostInput) -> Result<Post, ServiceError> {
        // ...
    }

    #[instrument(skip(self))]
    pub async fn delete(&self, id: i64) -> Result<(), ServiceError> {
        // ...
    }
}
