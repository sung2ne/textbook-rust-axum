pub struct Config {
    pub bind_addr: SocketAddr,
    pub service_name: String,
    pub database_url: String,
    pub jwt_secret: String,
    pub jwt_expiration_minutes: i64,
}
