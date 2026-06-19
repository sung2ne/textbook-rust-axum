use std::net::SocketAddr;
use tokio::net::TcpListener;
use crate::state::AppState;

pub async fn spawn_test_server(state: AppState) -> SocketAddr {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();

    let app = crate::router::create_router(state);

    tokio::spawn(async move {
        axum::serve(listener, app).await.unwrap();
    });

    addr
}
