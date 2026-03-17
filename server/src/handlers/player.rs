use axum::{
    extract::{Path, State},
    http::StatusCode,
    Json,
};
use sea_orm::EntityTrait;
use tracing::error;

use crate::{entities::player, AppState};

pub async fn list_players(
    State(state): State<AppState>,
) -> Result<Json<Vec<player::Model>>, StatusCode> {
    let players = player::Entity::find()
        .all(&state.db)
        .await
        .inspect_err(|e| error!("{e:?}"))
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    Ok(Json(players))
}

pub async fn get_player(
    State(state): State<AppState>,
    Path(player_id): Path<i64>,
) -> Result<Json<player::Model>, StatusCode> {
    let player = player::Entity::find_by_id(player_id)
        .one(&state.db)
        .await
        .inspect_err(|e| error!("{e:?}"))
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
        .ok_or(StatusCode::NOT_FOUND)?;
    Ok(Json(player))
}
