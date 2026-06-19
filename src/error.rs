impl AppError {
    /// Internal 에러의 로그용 안전한 요약을 생성합니다.
    fn safe_log_message(&self) -> String {
        match self {
            AppError::Internal(err) => {
                let msg = format!("{err:?}");
                mask_sensitive(&msg)
            }
            other => format!("{other}"),
        }
    }
}

/// 알려진 민감 패턴을 마스킹합니다.
fn mask_sensitive(input: &str) -> String {
    let mut result = input.to_string();

    // DB 접속 URL 패턴: postgres://user:pass@host:port/db
    let db_url_re = regex::Regex::new(
        r"postgres://[^@]+@[^\s/]+",
    ).unwrap();
    result = db_url_re.replace_all(&result, "postgres://***@***").to_string();

    // IP:포트 패턴 (내부망)
    let ip_re = regex::Regex::new(
        r"\b(?:10\.\d{1,3}|172\.(?:1[6-9]|2\d|3[01])|192\.168)\.\d{1,3}\.\d{1,3}(?::\d+)?\b",
    ).unwrap();
    result = ip_re.replace_all(&result, "[MASKED_IP]").to_string();

    // 이메일 패턴
    let email_re = regex::Regex::new(
        r"[a-zA-Z0-9._%+-]+@[a-zA-Z0-9.-]+\.[a-zA-Z]{2,}",
    ).unwrap();
    result = email_re.replace_all(&result, "[MASKED_EMAIL]").to_string();

    result
}
