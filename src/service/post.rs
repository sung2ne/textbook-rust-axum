pub async fn create(
    &self,
    input: CreatePostInput,
    author_id: i64,
) -> Result<Post, ServiceError> {
    let post = self.repo.insert(input, author_id).await?;
    Ok(post)
}
