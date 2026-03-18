use axum::{
    extract::{Path, State},
    http::StatusCode,
    Json,
};
use sea_orm::EntityTrait;
use tracing::error;

use crate::{entities::parent, AppState};

pub async fn list_parents(
    State(state): State<AppState>,
) -> Result<Json<Vec<parent::Model>>, StatusCode> {
    let parents = parent::Entity::find()
        .all(&state.db)
        .await
        .inspect_err(|e| error!("{e:?}"))
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    Ok(Json(parents))
}

pub async fn get_parent(
    State(state): State<AppState>,
    Path(parent_id): Path<i64>,
) -> Result<Json<parent::Model>, StatusCode> {
    let parent = parent::Entity::find_by_id(parent_id)
        .one(&state.db)
        .await
        .inspect_err(|e| error!("{e:?}"))
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
        .ok_or(StatusCode::NOT_FOUND)?;
    Ok(Json(parent))
}
