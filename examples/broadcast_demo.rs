use tokio::sync::broadcast;

#[tokio::main]
async fn main() {
    let (tx, _) = broadcast::channel::<String>(16);

    // 수신자 3명 생성
    let mut rx1 = tx.subscribe();
    let mut rx2 = tx.subscribe();
    let mut rx3 = tx.subscribe();

    // 메시지 발행
    tx.send("댓글이 달렸습니다: post_id=42".to_string())
        .unwrap();

    // 세 수신자 모두 같은 메시지를 받음
    println!("rx1: {}", rx1.recv().await.unwrap());
    println!("rx2: {}", rx2.recv().await.unwrap());
    println!("rx3: {}", rx3.recv().await.unwrap());
}
