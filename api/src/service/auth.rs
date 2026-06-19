pub async fn login(
    &self,
    email: &str,
    password: &str,
) -> Result<TokenPair, AppError> {
    let user = self.user_repo.find_by_email(email).await?;

    // CPU 바운드 작업을 blocking 스레드로 분리
    let password = password.to_string();
    let hash = user.password_hash.clone();

    let valid = tokio::task::spawn_blocking(move || {
        argon2::verify_password(password.as_bytes(), &hash)
    })
    .await
    .map_err(|e| AppError::Internal(e.into()))?;

    if valid.is_err() {
        return Err(AppError::InvalidCredentials);
    }

    let tokens = self.generate_tokens(&user)?;
    Ok(tokens)
}
