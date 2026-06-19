use sqlx::PgPool;
use testcontainers::runners::AsyncRunner;
use testcontainers_modules::postgres::Postgres;

#[tokio::test]
async fn postgres_container_starts() {
    // 1. PostgreSQL 컨테이너 시작
    let container = Postgres::default()
        .start()
        .await
        .expect("PostgreSQL 컨테이너 시작 실패");

    // 2. 호스트 포트 가져오기
    let host_port = container
        .get_host_port_ipv4(5432)
        .await
        .expect("포트 매핑 실패");

    // 3. 연결 URL 구성
    let database_url = format!(
        "postgres://postgres:postgres@127.0.0.1:{}/postgres",
        host_port
    );

    // 4. sqlx로 연결 테스트
    let pool = PgPool::connect(&database_url)
        .await
        .expect("DB 연결 실패");

    let row: (i64,) = sqlx::query_as("SELECT 1")
        .fetch_one(&pool)
        .await
        .expect("쿼리 실패");

    assert_eq!(row.0, 1);

    // 5. container가 drop되면 자동 정리
}
