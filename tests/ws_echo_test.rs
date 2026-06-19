use futures_util::{SinkExt, StreamExt};
use tokio_tungstenite::connect_async;
use tokio_tungstenite::tungstenite::Message;

#[tokio::test]
async fn test_ws_echo() {
    let state = create_test_state().await;
    let addr = spawn_test_server(state).await;

    let url = format!("ws://{addr}/ws");
    let (mut ws, _) = connect_async(url).await.unwrap();

    // 메시지 전송
    ws.send(Message::Text("hello".into())).await.unwrap();

    // 에코 수신
    let msg = ws.next().await.unwrap().unwrap();
    assert_eq!(msg, Message::Text("hello".into()));

    // 연결 종료
    ws.close(None).await.unwrap();
}
