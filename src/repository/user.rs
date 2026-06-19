impl UserRepository {
    pub async fn update_password_hash(
        &self,
        user_id: i64,
        new_hash: &str,
    ) -> Result<(), RepositoryError> {
        sqlx::query!(
            r#"UPDATE users
            SET password_hash = $1, updated_at = NOW()
            WHERE id = $2"#,
            new_hash,
            user_id
        )
        .execute(&self.pool)
        .await?;

        Ok(())
    }
}
