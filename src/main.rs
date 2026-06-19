let app = axum::Router::new()
    .route("/posts", axum::routing::post(posts::create_post))
    .route("/posts", axum::routing::get(posts::list_posts))
    .route("/posts/{id}", axum::routing::get(posts::get_post))
    .route("/posts/{id}", axum::routing::patch(posts::update_post))
    .route("/posts/{id}", axum::routing::delete(posts::delete_post))
    .with_state(state);
