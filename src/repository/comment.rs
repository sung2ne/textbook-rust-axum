use std::sync::Arc;
use async_trait::async_trait;

use crate::domain::comment::{Comment, CreateCommentInput};
use crate::repository::post::RepositoryError;

#[async_trait]
pub trait CommentRepository {
    async fn insert(
        &self,
        post_id: i64,
        input: CreateCommentInput,
    ) -> Result<Comment, RepositoryError>;
    async fn list_by_post(&self, post_id: i64) -> Result<Vec<Comment>, RepositoryError>;
    async fn find_by_id(&self, id: i64) -> Result<Option<Comment>, RepositoryError>;
}

pub type DynCommentRepository = Arc<dyn CommentRepository + Send + Sync>;
