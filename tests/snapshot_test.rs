use axum::body::Body;
use http::StatusCode;
use insta::assert_json_snapshot;
use serde_json::json;
use tower::ServiceExt;

mod common;

#[tokio::test]
async fn snapshot_create_post_response() {
    let ctx = common::TestContext::new();

    // 회원가입 + 로그인
    let token = common::signup_and_login_with_ctx(&ctx).await;

    // 글 작성
    let response = ctx.app()
        .oneshot(common::with_token(
            common::post_json("/posts", &json!({
                "title": "스냅샷 테스트 글",
                "content": "이 응답 구조를 고정합니다"
            })),
            &token,
        ))
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::CREATED);

    let json = common::response_json(response).await;

    // 변동 필드를 redaction으로 치환
    assert_json_snapshot!(json, {
        ".id" => "[id]",
        ".author_id" => "[author_id]",
        ".created_at" => "[timestamp]",
        ".updated_at" => "[timestamp]",
    });
}
