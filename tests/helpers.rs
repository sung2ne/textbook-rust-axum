use axum::body::Body;
use axum::http::{Method, Request, StatusCode};
use axum::Router;
use serde_json::Value;
use tower::ServiceExt;

pub struct TestClient {
    app: Router,
}

impl TestClient {
    pub fn new(app: Router) -> Self {
        Self { app }
    }

    pub async fn get(&self, uri: &str) -> TestResponse {
        self.request(Method::GET, uri, Body::empty(), None).await
    }

    pub async fn post_json(&self, uri: &str, body: &Value) -> TestResponse {
        let body = Body::from(serde_json::to_vec(body).unwrap());
        self.request(Method::POST, uri, body, None).await
    }

    pub async fn post_json_with_token(
        &self,
        uri: &str,
        body: &Value,
        token: &str,
    ) -> TestResponse {
        let body = Body::from(serde_json::to_vec(body).unwrap());
        self.request(Method::POST, uri, body, Some(token)).await
    }

    pub async fn get_with_token(&self, uri: &str, token: &str) -> TestResponse {
        self.request(Method::GET, uri, Body::empty(), Some(token)).await
    }

    async fn request(
        &self,
        method: Method,
        uri: &str,
        body: Body,
        token: Option<&str>,
    ) -> TestResponse {
        let mut builder = Request::builder()
            .method(method)
            .uri(uri)
            .header("Content-Type", "application/json");

        if let Some(token) = token {
            builder = builder.header("Authorization", format!("Bearer {token}"));
        }

        let request = builder.body(body).unwrap();
        let response = self.app.clone().oneshot(request).await.unwrap();

        let status = response.status();
        let body = axum::body::to_bytes(response.into_body(), usize::MAX)
            .await
            .unwrap();
        let json: Value = serde_json::from_slice(&body).unwrap_or(Value::Null);

        TestResponse { status, json }
    }
}

pub struct TestResponse {
    pub status: StatusCode,
    pub json: Value,
}
