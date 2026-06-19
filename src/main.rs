use std::time::Duration;

mod config;
mod error;
mod handler;
mod middleware;
mod repository;
mod router;
mod service;
mod shutdown;
mod telemetry;

use crate::config::load_config;
use crate::router::create_router;
use crate::shutdown::shutdown_signal;
use crate::telemetry::init_telemetry;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // 1. 텔레메트리 초기화 (가장 먼저, 이후 모든 로그를 수집)
    let _otel_guard = init_telemetry()?;

    // 2. 설정 로드
    let config = load_config()?;

    // 3. DB 풀 생성
    let pool = sqlx::PgPool::connect(&config.database_url).await?;
    sqlx::migrate!("./migrations").run(&pool).await?;

    // 4. 라우터 구성
    let app = create_router(pool.clone());

    // 5. 서버 시작
    let addr = format!("0.0.0.0:{}", config.port);
    let listener = tokio::net::TcpListener::bind(&addr).await?;
    tracing::info!(addr = %addr, "서버 시작");

    // 6. graceful shutdown 연결
    let server = axum::serve(listener, app)
        .with_graceful_shutdown(shutdown_signal());

    if let Err(e) = server.await {
        tracing::error!(error = %e, "서버 에러");
    }

    // 7. 리소스 정리 (타임아웃 10초)
    tracing::info!("리소스 정리를 시작합니다");
    tokio::select! {
        _ = async {
            pool.close().await;
            tracing::info!("DB 커넥션 풀 종료");
        } => {}
        _ = tokio::time::sleep(Duration::from_secs(10)) => {
            tracing::warn!("리소스 정리 타임아웃");
        }
    }

    // 8. _otel_guard drop → TracerProvider/MeterProvider shutdown
    tracing::info!("서버 종료 완료");

    Ok(())
    // _otel_guard가 여기서 drop됨
}
