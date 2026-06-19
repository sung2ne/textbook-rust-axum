impl CommentService {
    pub async fn create(
        &self,
        post_id: i64,
        input: CreateCommentInput,
    ) -> Result<Comment, ServiceError> {
        if input.body.trim().is_empty() {
            return Err(ServiceError::EmptyTitle);
        }

        // 부모 게시글이 존재하는지 먼저 확인
        let parent = self
            .posts_repo
            .find_by_id(post_id)
            .await
            .map_err(|_| ServiceError::Internal)?;
        if parent.is_none() {
            return Err(ServiceError::NotFound(post_id));
        }

        self.comments_repo
            .insert(post_id, input)
            .await
            .map_err(|_| ServiceError::Internal)
    }

    pub async fn list_by_post(&self, post_id: i64) -> Result<Vec<Comment>, ServiceError> {
        self.comments_repo
            .list_by_post(post_id)
            .await
            .map_err(|_| ServiceError::Internal)
    }
}
