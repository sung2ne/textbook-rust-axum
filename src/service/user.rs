pub async fn login(&self, input: LoginInput) -> Result<User, ServiceError> {
    let user = self
        .repo
        .find_by_email(&input.email)
        .await?
        .ok_or_else(|| {
            ServiceError::Validation("이메일 또는 비밀번호가 올바르지 않습니다".to_string())
        })?;

    let result = password::verify_and_maybe_rehash(&input.password, &user.password_hash)
        .map_err(|e| ServiceError::PasswordHash(e))?;

    if !result.is_valid {
        return Err(ServiceError::Validation(
            "이메일 또는 비밀번호가 올바르지 않습니다".to_string(),
        ));
    }

    // bcrypt → argon2 재해싱이 필요하면 DB 업데이트
    if result.needs_rehash {
        if let Some(new_hash) = result.new_hash {
            tracing::info!(user_id = user.id, "bcrypt → argon2 해시 이관");
            self.repo.update_password_hash(user.id, &new_hash).await?;
        }
    }

    Ok(user)
}
