use axum::{extract::State, Json};
use sea_orm::EntityTrait;

use crate::{entities::player, AppState};

#[axum::debug_handler]
pub async fn list_players(State(state): State<AppState>) -> Json<Vec<player::Model>> {
    let players = player::Entity::find().all(&state.db).await.unwrap();
    Json(players)
}
