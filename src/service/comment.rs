use tokio::sync::broadcast;
use crate::domain::notification::Notification;

pub struct CommentService {
    posts_repo: Arc<dyn PostRepository + Send + Sync>,
    comments_repo: Arc<dyn CommentRepository + Send + Sync>,
    notify_tx: broadcast::Sender<Notification>,
}

impl CommentService {
    pub fn new(
        posts_repo: Arc<dyn PostRepository + Send + Sync>,
        comments_repo: Arc<dyn CommentRepository + Send + Sync>,
        notify_tx: broadcast::Sender<Notification>,
    ) -> Self {
        Self {
            posts_repo,
            comments_repo,
            notify_tx,
        }
    }
}
