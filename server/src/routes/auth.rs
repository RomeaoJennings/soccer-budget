use axum::{routing::post, Router};

use crate::{handlers::auth::login, AppState};

pub fn auth_routes() -> Router<AppState> {
    Router::new().route("/api/auth/login", post(login))
}
