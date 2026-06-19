use sqlx::postgres::PgPoolOptions;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    dotenvy::dotenv().ok();
    let config = Arc::new(Config::from_env()?);

    let pool = PgPoolOptions::new()
        .max_connections(5)
        .connect(&config.database_url)
        .await?;

    // 앱 부팅 시 마이그레이션 자동 적용.
    sqlx::migrate!("./migrations")
        .run(&pool)
        .await?;

    // ... 이하 기존 조립 순서 동일
    let repo: DynPostRepository = Arc::new(InMemoryPostRepository::new());
    let posts_service = Arc::new(PostService::new(repo));
    let state = AppState {
        config: config.clone(),
        pool: pool.clone(),
        posts_service,
    };

    let app = app_routes().with_state(state);
    let listener = tokio::net::TcpListener::bind(config.bind_addr).await?;
    println!(
        "{} listening on http://{}",
        config.service_name,
        listener.local_addr()?
    );
    axum::serve(listener, app).await?;
    Ok(())
}
