use std::sync::Arc;

use sqlx::PgPool;

use crate::config::Config;
use crate::service::post::PostService;

#[derive(Clone)]
pub struct AppState {
    pub config: Arc<Config>,
    pub pool: PgPool,
    pub posts_service: Arc<PostService>,
}
