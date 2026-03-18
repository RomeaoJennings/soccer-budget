use axum::{routing::get, Router};

use crate::{
    handlers::team::{get_team, list_parent_teams, list_teams},
    AppState,
};

pub fn team_routes() -> Router<AppState> {
    Router::new()
        .route("/api/teams", get(list_teams))
        .route("/api/teams/{team_id}", get(get_team))
        .route("/api/parents/{parent_id}/teams", get(list_parent_teams))
}
