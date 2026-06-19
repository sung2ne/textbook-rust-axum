use tokio::sync::Semaphore;

#[derive(Clone)]
pub struct AppState {
    pub config: Arc<Config>,
    pub pool: PgPool,
    pub posts_service: Arc<PostService>,
    pub comments_service: Arc<CommentService>,
    pub notify_tx: broadcast::Sender<Notification>,
    pub ws_semaphore: Arc<Semaphore>,
}
