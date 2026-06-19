use crate::error::AppError;
use crate::model::{Post, User};
use uuid::Uuid;

#[trait_variant::make(Send)]
pub trait PostRepository {
    async fn find_by_id(&self, id: Uuid) -> Result<Option<Post>, AppError>;
    async fn find_all(&self, offset: i64, limit: i64) -> Result<Vec<Post>, AppError>;
    async fn create(&self, post: Post) -> Result<Post, AppError>;
    async fn update(&self, post: Post) -> Result<Post, AppError>;
    async fn delete(&self, id: Uuid) -> Result<(), AppError>;
}
