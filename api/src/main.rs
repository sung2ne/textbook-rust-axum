// Docker CPU 제한이 있다면 명시, 없으면 기본값 사용
// 환경 변수로 제어할 수도 있음
#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // 기본값 유지 — 대부분의 경우 최적
    // ...
}
