async fn delete(&self, id: i64) -> Result<bool, RepositoryError> {
    let result = sqlx::query!(
        r#"DELETE FROM posts WHERE id = $1"#,
        id,
    )
    .execute(&self.pool)
    .await
    .map_err(|_| RepositoryError::Backend)?;

    Ok(result.rows_affected() == 1)
}
