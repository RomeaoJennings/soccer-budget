use axum::{routing::get, Router};
use tower_http::trace::TraceLayer;

use crate::AppState;

pub mod auth;
pub mod budget;
pub mod parent;
pub mod player;
pub mod team;

pub fn create_router(state: AppState) -> Router {
    Router::new()
        .merge(auth::auth_routes())
        .merge(budget::budget_routes())
        .merge(parent::parent_routes())
        .merge(player::player_routes())
        .merge(team::team_routes())
        .route("/health", get(|| async { "Healthy" }))
        .layer(TraceLayer::new_for_http())
        .with_state(state)
}
