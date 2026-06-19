pub fn app_router() -> Router<AppState> {
    Router::new()
        .merge(auth_routes())
        .merge(me_routes())
        .nest("/posts", post_routes())
}

fn auth_routes() -> Router<AppState> {
    Router::new()
        .route("/signup", post(signup))
        .route("/login", post(login))
}

fn me_routes() -> Router<AppState> {
    Router::new()
        .route("/me", get(get_me))
}

fn post_routes() -> Router<AppState> {
    Router::new()
        .route("/", get(list_posts).post(create_post))
        .route("/{id}", get(get_post))
        .route("/{id}/comments", post(create_comment))
}
