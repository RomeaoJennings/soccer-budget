use axum::{
    extract::{Path, State},
    http::StatusCode,
    Extension, Json,
};
use sea_orm::{ColumnTrait, EntityTrait, QueryFilter};
use tracing::error;

use crate::{
    auth::Claims,
    entities::{parent, parent_to_player, team, team_to_player},
    AppState,
};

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

pub async fn list_parent_teams(
    Extension(claims): Extension<Claims>,
    State(state): State<AppState>,
    Path(parent_id): Path<i64>,
) -> Result<Json<Vec<team::Model>>, StatusCode> {
    if !claims.is_admin && claims.sub != parent_id.to_string() {
        return Err(StatusCode::FORBIDDEN);
    }

    let player_ids: Vec<i64> = parent_to_player::Entity::find()
        .filter(parent_to_player::Column::ParentId.eq(parent_id))
        .all(&state.db)
        .await
        .inspect_err(|e| error!("{e:?}"))
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
        .into_iter()
        .map(|r| r.player_id)
        .collect();

    let team_ids: Vec<i64> = team_to_player::Entity::find()
        .filter(team_to_player::Column::PlayerId.is_in(player_ids))
        .all(&state.db)
        .await
        .inspect_err(|e| error!("{e:?}"))
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
        .into_iter()
        .map(|r| r.team_id)
        .collect();

    let teams = team::Entity::find()
        .filter(team::Column::Id.is_in(team_ids))
        .all(&state.db)
        .await
        .inspect_err(|e| error!("{e:?}"))
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    Ok(Json(teams))
}
