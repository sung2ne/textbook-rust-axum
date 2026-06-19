use axum::body::Body;
use http::StatusCode;
use serde_json::json;
use tower::ServiceExt;

mod common;

#[tokio::test]
async fn full_auth_flow() {
    // 1. 테스트 환경 구성 (PostgreSQL 컨테이너 + 마이그레이션)
    let ctx = common::IntegrationTestContext::new().await;

    // 2. 회원가입 — Alice
    let (app, _) = ctx.app_with_db();
    let response = app
        .oneshot(common::post_json("/signup", &json!({
            "email": "alice@test.com",
            "password": "pass1234",
            "display_name": "Alice"
        })))
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::CREATED);

    // 3. 회원가입 — Bob
    let (app, _) = ctx.app_with_db();
    let response = app
        .oneshot(common::post_json("/signup", &json!({
            "email": "bob@test.com",
            "password": "pass5678",
            "display_name": "Bob"
        })))
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::CREATED);

    // 4. 로그인 — Alice
    let (app, _) = ctx.app_with_db();
    let response = app
        .oneshot(common::post_json("/login", &json!({
            "email": "alice@test.com",
            "password": "pass1234"
        })))
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    let json = common::response_json(response).await;
    let alice_token = json["token"].as_str().unwrap().to_string();

    // 5. 로그인 — Bob
    let (app, _) = ctx.app_with_db();
    let response = app
        .oneshot(common::post_json("/login", &json!({
            "email": "bob@test.com",
            "password": "pass5678"
        })))
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    let json = common::response_json(response).await;
    let bob_token = json["token"].as_str().unwrap().to_string();

    // 6. 비인증 글 작성 시도 → 401
    let (app, _) = ctx.app_with_db();
    let response = app
        .oneshot(common::post_json("/posts", &json!({
            "title": "No Token",
            "content": "실패해야 함"
        })))
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::UNAUTHORIZED);

    // 7. Alice가 글 작성 → 201
    let (app, _) = ctx.app_with_db();
    let response = app
        .oneshot(common::with_token(
            common::post_json("/posts", &json!({
                "title": "Alice의 글",
                "content": "안녕하세요"
            })),
            &alice_token,
        ))
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::CREATED);
    let json = common::response_json(response).await;
    let post_id = json["id"].as_i64().unwrap();

    // 8. 비인증 글 조회 → 200 (공개)
    let (app, _) = ctx.app_with_db();
    let response = app
        .oneshot(common::get(&format!("/posts/{}", post_id)))
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::OK);

    // 9. Bob이 Alice의 글 수정 시도 → 403
    let (app, _) = ctx.app_with_db();
    let response = app
        .oneshot(common::with_token(
            common::patch_json(
                &format!("/posts/{}", post_id),
                &json!({"title": "Bob이 수정", "content": "실패해야 함"}),
            ),
            &bob_token,
        ))
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::FORBIDDEN);

    // 10. Alice가 자기 글 수정 → 200
    let (app, _) = ctx.app_with_db();
    let response = app
        .oneshot(common::with_token(
            common::patch_json(
                &format!("/posts/{}", post_id),
                &json!({"title": "수정됨", "content": "수정된 내용"}),
            ),
            &alice_token,
        ))
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::OK);

    // 11. Alice가 자기 글 삭제 → 204
    let (app, _) = ctx.app_with_db();
    let response = app
        .oneshot(common::with_token(
            common::delete(&format!("/posts/{}", post_id)),
            &alice_token,
        ))
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::NO_CONTENT);

    // 12. 삭제된 글 조회 → 404
    let (app, _) = ctx.app_with_db();
    let response = app
        .oneshot(common::get(&format!("/posts/{}", post_id)))
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::NOT_FOUND);
}
