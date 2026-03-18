use axum::{routing::get, Router};

use crate::{
    handlers::parent::{get_parent, list_parents},
    AppState,
};

pub fn parent_routes() -> Router<AppState> {
    Router::new()
        .route("/api/parents", get(list_parents))
        .route("/api/parents/{parent_id}", get(get_parent))
}
