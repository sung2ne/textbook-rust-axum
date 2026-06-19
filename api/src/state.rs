use crate::client::notification::NotificationClient;

#[derive(Clone)]
pub struct AppState {
    pub pool: sqlx::PgPool,
    // ... 기존 필드들
    pub notification_client: NotificationClient,
}
