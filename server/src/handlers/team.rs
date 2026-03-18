use axum::{
    extract::{Path, State},
    http::StatusCode,
    Json,
};
use sea_orm::EntityTrait;

use crate::{entities::team, log_err::LogErr, AppState};

pub async fn list_teams(
    State(state): State<AppState>,
) -> Result<Json<Vec<team::Model>>, StatusCode> {
    let teams = team::Entity::find()
        .all(&state.db)
        .await
        .log_err(StatusCode::INTERNAL_SERVER_ERROR)?;
    Ok(Json(teams))
}

pub async fn get_team(
    State(state): State<AppState>,
    Path(team_id): Path<i64>,
) -> Result<Json<team::Model>, StatusCode> {
    let team = team::Entity::find_by_id(team_id)
        .one(&state.db)
        .await
        .log_err(StatusCode::INTERNAL_SERVER_ERROR)?
        .ok_or(StatusCode::NOT_FOUND)?;
    Ok(Json(team))
}
