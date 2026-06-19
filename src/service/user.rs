use crate::auth::password;
use crate::domain::user::{SignupInput, User};
use crate::repository::user::DynUserRepository;
use crate::service::error::ServiceError;

impl UserService {
    pub async fn signup(&self, input: SignupInput) -> Result<User, ServiceError> {
        // 이메일 중복 검사
        if self.repo.find_by_email(&input.email).await?.is_some() {
            return Err(ServiceError::Validation(
                "이미 사용 중인 이메일입니다".to_string(),
            ));
        }

        // argon2id 해싱
        let password_hash = password::hash_password(&input.password)
            .map_err(|e| ServiceError::Repo(
                crate::repository::error::RepositoryError::Query(
                    sqlx::Error::Protocol(e.to_string()),
                ),
            ))?;

        let user = self
            .repo
            .insert(&input.email, &password_hash, &input.display_name)
            .await?;

        Ok(user)
    }
}
