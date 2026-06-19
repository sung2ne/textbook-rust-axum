use futures_util::{SinkExt, StreamExt};
use tokio_tungstenite::connect_async;
use tokio_tungstenite::tungstenite::{
    http::Request,
    Message,
};

#[tokio::test]
async fn test_comment_notification() {
    let state = create_test_state().await;
    let addr = spawn_test_server(state.clone()).await;

    // JWT 토큰 생성 (테스트 헬퍼)
    let token = create_test_token("testuser");

    // WebSocket 연결 (Authorization 헤더 포함)
    let request = Request::builder()
        .uri(format!("ws://{addr}/ws/notifications"))
        .header("Authorization", format!("Bearer {token}"))
        .header("Host", addr.to_string())
        .header("Connection", "Upgrade")
        .header("Upgrade", "websocket")
        .header("Sec-WebSocket-Version", "13")
        .header(
            "Sec-WebSocket-Key",
            tokio_tungstenite::tungstenite::handshake::client::generate_key(),
        )
        .body(())
        .unwrap();

    let (mut ws, _) = connect_async(request).await.unwrap();

    // 42번 게시글 구독
    ws.send(Message::Text(
        r#"{"action":"subscribe","post_id":42}"#.into(),
    ))
    .await
    .unwrap();

    // 잠시 대기 (구독 처리)
    tokio::time::sleep(std::time::Duration::from_millis(100)).await;

    // 댓글 생성 → 알림 발행
    state
        .comments_service
        .create(42, CreateCommentInput { body: "테스트 댓글".into() }, "other_user")
        .await
        .unwrap();

    // 알림 수신 (타임아웃 포함)
    let msg = tokio::time::timeout(
        std::time::Duration::from_secs(5),
        ws.next(),
    )
    .await
    .expect("타임아웃")
    .unwrap()
    .unwrap();

    if let Message::Text(text) = msg {
        let notification: serde_json::Value =
            serde_json::from_str(&text).unwrap();
        assert_eq!(notification["type"], "comment_added");
        assert_eq!(notification["post_id"], 42);
        assert_eq!(notification["actor"], "other_user");
    } else {
        panic!("텍스트 메시지가 아님: {:?}", msg);
    }

    ws.close(None).await.unwrap();
}
