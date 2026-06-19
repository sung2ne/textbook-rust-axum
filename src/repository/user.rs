use async_trait::async_trait;

use crate::domain::user::User;
use crate::repository::error::RepositoryError;

#[async_trait]
pub trait UserRepository {
    async fn insert(
        &self,
        email: &str,
        password_hash: &str,
        display_name: &str,
    ) -> Result<User, RepositoryError>;

    async fn find_by_email(&self, email: &str) -> Result<Option<User>, RepositoryError>;

    async fn find_by_id(&self, id: i64) -> Result<Option<User>, RepositoryError>;
}

pub type DynUserRepository = std::sync::Arc<dyn UserRepository + Send + Sync>;
