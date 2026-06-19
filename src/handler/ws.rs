pub async fn ws_notifications(
    ws: WebSocketUpgrade,
    State(state): State<AppState>,
    auth_user: AuthUser,
) -> Result<Response, AppError> {
    // Semaphore에서 permit 획득 시도 (논블로킹)
    let permit = state
        .ws_semaphore
        .clone()
        .try_acquire_owned()
        .map_err(|_| AppError::TooManyConnections)?;

    Ok(ws.on_upgrade(move |socket| {
        handle_notifications(socket, state, auth_user, permit)
    }))
}

async fn handle_notifications(
    socket: WebSocket,
    state: AppState,
    auth_user: AuthUser,
    _permit: tokio::sync::OwnedSemaphorePermit,
) {
    // _permit은 이 함수가 끝나면(연결이 종료되면) 자동으로 드롭
    // 드롭 시 permit이 반환되어 다른 연결이 들어올 수 있음

    // ... 기존 handle_notifications 로직 ...
}
