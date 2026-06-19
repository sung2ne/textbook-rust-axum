
pub struct PostService { /* ... */ }

impl PostService {
    pub async fn create(&self, input: CreatePostInput) -> Result<Post, ServiceError> {
        // ...
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn 제목이_비면_에러() {
        // ...
    }
}
