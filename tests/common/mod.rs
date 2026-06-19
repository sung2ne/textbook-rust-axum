pub struct TestContext {
    post_repo: Arc<InMemoryPostRepository>,
    user_repo: Arc<InMemoryUserRepository>,
    state: AppState,
}

impl TestContext {
    pub fn new() -> Self {
        let post_repo = Arc::new(InMemoryPostRepository::new());
        let user_repo = Arc::new(InMemoryUserRepository::new());
        let state = AppState::new_for_test(
            post_repo.clone() as DynPostRepository,
            user_repo.clone() as DynUserRepository,
        );
        Self {
            post_repo,
            user_repo,
            state,
        }
    }

    pub fn app(&self) -> Router {
        create_router(self.state.clone())
    }
}
