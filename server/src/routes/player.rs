use axum::{routing::get, Router};

use crate::{handlers::player::list_players, AppState};

pub fn player_routes() -> Router<AppState> {
    Router::new().route("/api/players", get(list_players))
}
