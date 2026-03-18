use axum::{middleware, routing::get, routing::post, Router};

use crate::{
    auth::auth_middleware,
    handlers::parent::{create_parent, get_parent, list_parent_teams, list_parents},
    AppState,
};

pub fn parent_routes() -> Router<AppState> {
    Router::new()
        .route("/api/parents", get(list_parents))
        .route("/api/parents/{parent_id}", get(get_parent))
        .route(
            "/api/parents/{parent_id}/teams",
            get(list_parent_teams).layer(middleware::from_fn(auth_middleware)),
        )
        .route(
            "/api/parents",
            post(create_parent).layer(middleware::from_fn(auth_middleware)),
        )
}
