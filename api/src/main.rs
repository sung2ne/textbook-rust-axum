use axum::Router;
use rustboard_proto::notification::notification_service_server::NotificationServiceServer;
use tokio::net::TcpListener;
use tonic::transport::Server as GrpcServer;
use tracing_subscriber::EnvFilter;

mod client;
mod handler;
mod repository;
mod router;
mod service;
mod state;

use state::AppState;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::from_default_env())
        .init();

    // 1. 공유 자원 초기화
    let pool = sqlx::PgPool::connect(
        &std::env::var("DATABASE_URL")
            .unwrap_or_else(|_| "postgres://localhost/rustboard".to_string()),
    )
    .await?;

    // 2. gRPC 알림 서비스 (같은 프로세스)
    let notifier = rustboard_notifier::service::NotifierService::new();
    let grpc_addr = "0.0.0.0:50051".parse()?;

    // 3. gRPC 클라이언트 (자기 자신에게 연결)
    let notification_client = client::notification::NotificationClient::connect(
        "http://127.0.0.1:50051",
    )
    .await?;

    // 4. Axum HTTP 서버
    let state = AppState {
        pool,
        notification_client,
    };
    let app = router::create_router(state);
    let http_addr = "0.0.0.0:3000";
    let http_listener = TcpListener::bind(http_addr).await?;

    tracing::info!("HTTP 서버: {http_addr}");
    tracing::info!("gRPC 서버: {grpc_addr}");

    // 5. 두 서버를 동시에 실행
    tokio::select! {
        result = axum::serve(http_listener, app) => {
            if let Err(e) = result {
                tracing::error!(error = %e, "HTTP 서버 에러");
            }
        }
        result = GrpcServer::builder()
            .add_service(NotificationServiceServer::new(notifier))
            .serve(grpc_addr) => {
            if let Err(e) = result {
                tracing::error!(error = %e, "gRPC 서버 에러");
            }
        }
    }

    Ok(())
}
