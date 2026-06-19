use crate::client::notification::NotificationClient;

pub struct CommentService {
    repo: Arc<dyn CommentRepository>,
    notification_client: NotificationClient,
}

impl CommentService {
    pub async fn create(
        &self,
        post_id: i64,
        input: CreateCommentInput,
        actor_name: &str,
    ) -> Result<Comment, AppError> {
        let comment = self.repo.create(post_id, input).await?;

        // gRPC로 알림 전송 (실패해도 댓글 생성은 유지)
        if let Err(e) = self
            .notification_client
            .send_comment_notification(
                &comment.post_author_id.to_string(),
                actor_name,
                post_id,
                comment.id,
            )
            .await
        {
            tracing::warn!(
                error = %e,
                post_id,
                "알림 전송 실패 (댓글은 정상 생성됨)"
            );
        }

        Ok(comment)
    }
}
