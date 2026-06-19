use moka::future::Cache;

pub struct AppState {
    pub pool: PgPool,
    pub user_repo: Arc<dyn UserRepository>,
    pub post_repo: Arc<dyn PostRepository>,
    pub jwt_config: JwtConfig,
    pub post_cache: Cache<String, Vec<PostSummary>>,
}

impl AppState {
    pub fn new(pool: PgPool, jwt_config: JwtConfig) -> Self {
        let post_cache = Cache::builder()
            .max_capacity(100)
            .time_to_live(std::time::Duration::from_secs(60))
            .build();

        Self {
            pool: pool.clone(),
            user_repo: Arc::new(PgUserRepository::new(pool.clone())),
            post_repo: Arc::new(PgPostRepository::new(pool)),
            jwt_config,
            post_cache,
        }
    }
}
