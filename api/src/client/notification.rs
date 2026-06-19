use rustboard_proto::notification::{
    notification_service_client::NotificationServiceClient,
    NotificationRequest, NotificationResponse, NotificationType,
};
use tonic::transport::Channel;
use tracing::{error, info};

#[derive(Clone)]
pub struct NotificationClient {
    inner: NotificationServiceClient<Channel>,
}

impl NotificationClient {
    pub async fn connect(addr: &str) -> Result<Self, tonic::transport::Error> {
        let inner = NotificationServiceClient::connect(
            addr.to_string(),
        )
        .await?;

        info!(addr, "gRPC 알림 클라이언트 연결");
        Ok(Self { inner })
    }

    pub async fn send_comment_notification(
        &self,
        recipient_id: &str,
        sender_name: &str,
        post_id: i64,
        comment_id: i64,
    ) -> Result<NotificationResponse, tonic::Status> {
        let mut client = self.inner.clone();

        let request = tonic::Request::new(NotificationRequest {
            recipient_id: recipient_id.to_string(),
            sender_name: sender_name.to_string(),
            notification_type: NotificationType::CommentAdded.into(),
            title: "새 댓글".to_string(),
            body: format!("{}님이 댓글을 달았습니다.", sender_name),
            metadata: [
                ("post_id".to_string(), post_id.to_string()),
                ("comment_id".to_string(), comment_id.to_string()),
            ]
            .into(),
        });

        let response = client.send(request).await?;
        Ok(response.into_inner())
    }
}
