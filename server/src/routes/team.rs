use axum::{routing::get, Router};

use crate::{
    handlers::team::{get_team, list_teams},
    AppState,
};

pub fn team_routes() -> Router<AppState> {
    Router::new()
        .route("/api/teams", get(list_teams))
        .route("/api/teams/{team_id}", get(get_team))
}
