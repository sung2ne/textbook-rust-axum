impl PostService {
    pub async fn delete(&self, id: i64) -> Result<(), ServiceError> {
        let removed = self
            .repo
            .delete(id)
            .await
            .map_err(|_| ServiceError::Internal)?;
        if removed {
            Ok(())
        } else {
            Err(ServiceError::NotFound(id))
        }
    }
}
