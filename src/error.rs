impl From<ServiceError> for AppError {
    fn from(err: ServiceError) -> Self {
        match err {
            ServiceError::NotFound { entity, id } => AppError::NotFound { entity, id },
            ServiceError::Validation(msg) => AppError::Validation(msg),
            ServiceError::Repo(repo_err) => AppError::Internal(repo_err.into()),
            ServiceError::PasswordHash(msg) => AppError::Internal(anyhow::anyhow!(msg)),
            ServiceError::Forbidden => AppError::Forbidden,
        }
    }
}
