impl Config {
    pub fn test_default() -> Self {
        Self {
            database_url: String::new(), // 테스트에서는 안 쓰임
            jwt_secret: "test-secret-key-for-testing-only".to_string(),
            jwt_expiration_minutes: 15,
            host: "127.0.0.1".to_string(),
            port: 3000,
        }
    }
}
