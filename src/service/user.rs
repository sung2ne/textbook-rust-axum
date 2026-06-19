use crate::auth::password;
use crate::domain::user::{LoginInput, User};

impl UserService {
    pub async fn login(&self, input: LoginInput) -> Result<User, ServiceError> {
        let user = self
            .repo
            .find_by_email(&input.email)
            .await?
            .ok_or_else(|| {
                ServiceError::Validation("이메일 또는 비밀번호가 올바르지 않습니다".to_string())
            })?;

        let is_valid = password::verify_password(&input.password, &user.password_hash)
            .map_err(|e| ServiceError::PasswordHash(e.to_string()))?;

        if !is_valid {
            return Err(ServiceError::Validation(
                "이메일 또는 비밀번호가 올바르지 않습니다".to_string(),
            ));
        }

        Ok(user)
    }
}
