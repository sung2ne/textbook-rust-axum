mod service;

use rustboard_proto::notification::notification_service_server::NotificationServiceServer;
use service::NotifierService;
use tonic::transport::Server;
use tracing_subscriber::EnvFilter;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::from_default_env())
        .init();

    let addr = "0.0.0.0:50051".parse()?;
    let notifier = NotifierService::new();

    tracing::info!(%addr, "gRPC 서버 시작");

    Server::builder()
        .add_service(NotificationServiceServer::new(notifier))
        .serve(addr)
        .await?;

    Ok(())
}
