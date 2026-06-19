use rustboard_domain::model::Post;
use rustboard_proto::notification::NotificationRequest;

impl From<&Post> for NotificationRequest {
    fn from(post: &Post) -> Self {
        NotificationRequest {
            recipient_id: post.author_id.to_string(),
            sender_name: String::new(),
            notification_type: 0,
            title: format!("게시글: {}", post.title),
            body: String::new(),
            metadata: Default::default(),
        }
    }
}
