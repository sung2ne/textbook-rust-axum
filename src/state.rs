use std::sync::Arc;

use crate::config::Config;
use crate::service::post::PostService;
use crate::service::user::UserService;
use crate::repository::post::DynPostRepository;
use crate::repository::user::DynUserRepository;

#[derive(Clone)]
pub struct AppState {
    pub config: Arc<Config>,
    pub posts_service: Arc<PostService>,
    pub users_service: Arc<UserService>,
}

impl AppState {
    pub fn new_for_test(
        post_repo: DynPostRepository,
        user_repo: DynUserRepository,
    ) -> Self {
        let config = Arc::new(Config::test_default());
        let posts_service = Arc::new(PostService::new(post_repo));
        let users_service = Arc::new(UserService::new(user_repo));
        Self {
            config,
            posts_service,
            users_service,
        }
    }
}
