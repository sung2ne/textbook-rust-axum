/// 게시글 조회 인터페이스
/// api와 notifier 모두 이 트레이트를 사용할 수 있음
#[trait_variant::make(Send)]
pub trait PostRepository {
    async fn find_by_id(&self, id: uuid::Uuid)
        -> Result<Option<crate::model::Post>, crate::error::AppError>;
    async fn find_all(&self, offset: i64, limit: i64)
        -> Result<Vec<crate::model::Post>, crate::error::AppError>;
    async fn create(&self, post: crate::model::Post)
        -> Result<crate::model::Post, crate::error::AppError>;
    async fn update(&self, post: crate::model::Post)
        -> Result<crate::model::Post, crate::error::AppError>;
    async fn delete(&self, id: uuid::Uuid)
        -> Result<(), crate::error::AppError>;
}
