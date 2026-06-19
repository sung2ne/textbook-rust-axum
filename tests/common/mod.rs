pub async fn get_test_pool() -> PgPool {
    if let Ok(url) = std::env::var("DATABASE_URL") {
        // CI services 블록에서 제공하는 URL 사용
        PgPool::connect(&url).await.expect("DB 연결 실패")
    } else {
        // 로컬: testcontainers로 새 컨테이너 시작
        // (IntegrationTestContext::new() 내부 로직)
        panic!("DATABASE_URL이 없으면 testcontainers를 사용하세요")
    }
}
