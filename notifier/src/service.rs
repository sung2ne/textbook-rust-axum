use rustboard_domain::repository::PostRepository;

pub struct NotifierService<R: PostRepository> {
    post_repo: R,
}

impl<R: PostRepository> NotifierService<R> {
    pub fn new(post_repo: R) -> Self {
        Self { post_repo }
    }

    pub async fn send_with_post_info(
        &self,
        post_id: uuid::Uuid,
        recipient_id: &str,
    ) -> Result<(), Box<dyn std::error::Error>> {
        // domain의 트레이트를 통해 접근 — api에 직접 의존하지 않음
        if let Some(post) = self.post_repo.find_by_id(post_id).await? {
            tracing::info!(
                title = %post.title,
                recipient = %recipient_id,
                "게시글 정보 포함 알림 전송"
            );
        }
        Ok(())
    }
}
