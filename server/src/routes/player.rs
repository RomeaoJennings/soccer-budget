use axum::{middleware, routing::get, Router};

use crate::{
    auth::auth_middleware,
    handlers::player::{get_player, list_players},
    AppState,
};

pub fn player_routes() -> Router<AppState> {
    Router::new()
        .route("/api/players", get(list_players))
        .route("/api/players/{player_id}", get(get_player))
        .layer(middleware::from_fn(auth_middleware))
}
