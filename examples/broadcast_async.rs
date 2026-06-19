use tokio::sync::broadcast;

#[tokio::main]
async fn main() {
    let (tx, _) = broadcast::channel::<String>(16);

    // 수신자 태스크 3개 생성
    for i in 1..=3 {
        let mut rx = tx.subscribe();
        tokio::spawn(async move {
            while let Ok(msg) = rx.recv().await {
                println!("[수신자 {i}] {msg}");
            }
        });
    }

    // 잠시 대기 후 메시지 발행
    tokio::time::sleep(std::time::Duration::from_millis(100)).await;

    tx.send("첫 번째 알림".to_string()).unwrap();
    tx.send("두 번째 알림".to_string()).unwrap();

    // 수신자가 처리할 시간
    tokio::time::sleep(std::time::Duration::from_millis(100)).await;
}
