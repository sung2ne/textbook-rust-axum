use crate::domain::notification::Notification;

impl CommentService {
    pub async fn create(
        &self,
        post_id: i64,
        input: CreateCommentInput,
        actor_name: &str,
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

        let comment = self
            .comments_repo
            .insert(post_id, input)
            .await
            .map_err(|_| ServiceError::Internal)?;

        // 댓글 생성 알림 발행 (수신자가 없어도 무시)
        let _ = self.notify_tx.send(Notification {
            event_type: "comment_added".to_string(),
            post_id,
            comment_id: Some(comment.id),
            actor: actor_name.to_string(),
            message: format!(
                "{}님이 {}번 게시글에 댓글을 달았습니다",
                actor_name, post_id
            ),
        });

        Ok(comment)
    }
}
