#[derive(Debug, Clone, Deserialize)]
#[serde(tag = "action")]
pub enum ClientMessage {
    #[serde(rename = "subscribe")]
    Subscribe { post_id: i64 },
    #[serde(rename = "unsubscribe")]
    Unsubscribe { post_id: i64 },
}
