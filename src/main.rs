mod telemetry;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    dotenvy::dotenv().ok();
    telemetry::init_subscriber();

    let config = std::sync::Arc::new(crate::config::Config::from_env()?);
    // ... 이하 동일
