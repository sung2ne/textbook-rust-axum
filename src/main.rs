let ws_semaphore = Arc::new(Semaphore::new(1000));

let state = AppState {
    config: config.clone(),
    pool: pool.clone(),
    posts_service,
    comments_service,
    notify_tx,
    ws_semaphore,
};
