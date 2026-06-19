Router::new()
    .route("/{id}", get(get_post))
// 경로: /posts/{id}
