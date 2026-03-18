use axum::{
    extract::{Path, State},
    http::StatusCode,
    Extension, Json,
};
use sea_orm::{ColumnTrait, EntityTrait, QueryFilter};

use crate::{
    auth::Claims,
    entities::{parent_to_player, team, team_to_player, team_to_treasurer},
    log_err::LogErr,
    AppState,
};

pub async fn list_teams(
    Extension(claims): Extension<Claims>,
    State(state): State<AppState>,
) -> Result<Json<Vec<team::Model>>, StatusCode> {
    if claims.is_admin {
        let teams = team::Entity::find()
            .all(&state.db)
            .await
            .log_err(StatusCode::INTERNAL_SERVER_ERROR)?;
        return Ok(Json(teams));
    }

    let parent_id: i64 = claims.sub.parse().map_err(|_| StatusCode::UNAUTHORIZED)?;

    let player_ids: Vec<i64> = parent_to_player::Entity::find()
        .filter(parent_to_player::Column::ParentId.eq(parent_id))
        .all(&state.db)
        .await
        .log_err(StatusCode::INTERNAL_SERVER_ERROR)?
        .into_iter()
        .map(|r| r.player_id)
        .collect();

    let child_team_ids: Vec<i64> = team_to_player::Entity::find()
        .filter(team_to_player::Column::PlayerId.is_in(player_ids))
        .all(&state.db)
        .await
        .log_err(StatusCode::INTERNAL_SERVER_ERROR)?
        .into_iter()
        .map(|r| r.team_id)
        .collect();

    let treasurer_team_ids: Vec<i64> = team_to_treasurer::Entity::find()
        .filter(team_to_treasurer::Column::ParentId.eq(parent_id))
        .all(&state.db)
        .await
        .log_err(StatusCode::INTERNAL_SERVER_ERROR)?
        .into_iter()
        .map(|r| r.team_id)
        .collect();

    let mut all_ids = child_team_ids;
    all_ids.extend(treasurer_team_ids);
    all_ids.sort();
    all_ids.dedup();

    let teams = team::Entity::find()
        .filter(team::Column::Id.is_in(all_ids))
        .all(&state.db)
        .await
        .log_err(StatusCode::INTERNAL_SERVER_ERROR)?;

    Ok(Json(teams))
}

pub async fn get_team(
    Extension(claims): Extension<Claims>,
    State(state): State<AppState>,
    Path(team_id): Path<i64>,
) -> Result<Json<team::Model>, StatusCode> {
    if !claims.is_admin {
        let parent_id: i64 = claims.sub.parse().map_err(|_| StatusCode::UNAUTHORIZED)?;

        let player_ids: Vec<i64> = parent_to_player::Entity::find()
            .filter(parent_to_player::Column::ParentId.eq(parent_id))
            .all(&state.db)
            .await
            .log_err(StatusCode::INTERNAL_SERVER_ERROR)?
            .into_iter()
            .map(|r| r.player_id)
            .collect();

        let has_child = team_to_player::Entity::find()
            .filter(team_to_player::Column::TeamId.eq(team_id))
            .filter(team_to_player::Column::PlayerId.is_in(player_ids))
            .one(&state.db)
            .await
            .log_err(StatusCode::INTERNAL_SERVER_ERROR)?
            .is_some();

        let is_treasurer = team_to_treasurer::Entity::find()
            .filter(team_to_treasurer::Column::TeamId.eq(team_id))
            .filter(team_to_treasurer::Column::ParentId.eq(parent_id))
            .one(&state.db)
            .await
            .log_err(StatusCode::INTERNAL_SERVER_ERROR)?
            .is_some();

        if !has_child && !is_treasurer {
            return Err(StatusCode::FORBIDDEN);
        }
    }

    let team = team::Entity::find_by_id(team_id)
        .one(&state.db)
        .await
        .log_err(StatusCode::INTERNAL_SERVER_ERROR)?
        .ok_or(StatusCode::NOT_FOUND)?;
    Ok(Json(team))
}
