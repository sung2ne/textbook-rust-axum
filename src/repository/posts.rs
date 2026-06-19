match result {
    Err(sqlx::Error::Database(db_err))
        if db_err.is_unique_violation() =>
    {
        Err(RepositoryError::Conflict)
    }
    other => other.map_err(RepositoryError::from),
}
