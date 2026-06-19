use std::sync::Arc;

use sqlx::PgPool;

use crate::config::Config;
use crate::service::comment::CommentService;
use crate::service::post::PostService;
use crate::service::user::UserService;

#[derive(Clone)]
pub struct AppState {
    pub config: Arc<Config>,
    pub pool: PgPool,
    pub posts_service: Arc<PostService>,
    pub comments_service: Arc<CommentService>,
    pub users_service: Arc<UserService>,
}
