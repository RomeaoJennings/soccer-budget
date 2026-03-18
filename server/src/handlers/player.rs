use axum::{
    extract::{Path, State},
    http::StatusCode,
    Extension, Json,
};
use sea_orm::{ColumnTrait, EntityTrait, QueryFilter};

use crate::{
    auth::Claims,
    entities::{parent_to_player, player, team_to_player, team_to_treasurer},
    log_err::LogErr,
    AppState,
};

pub async fn list_players(
    Extension(claims): Extension<Claims>,
    State(state): State<AppState>,
) -> Result<Json<Vec<player::Model>>, StatusCode> {
    if !claims.is_admin {
        return Err(StatusCode::FORBIDDEN);
    }
    let players = player::Entity::find()
        .all(&state.db)
        .await
        .log_err(StatusCode::INTERNAL_SERVER_ERROR)?;
    Ok(Json(players))
}

pub async fn get_player(
    Extension(claims): Extension<Claims>,
    State(state): State<AppState>,
    Path(player_id): Path<i64>,
) -> Result<Json<player::Model>, StatusCode> {
    if !claims.is_admin {
        let parent_id: i64 = claims.sub.parse().map_err(|_| StatusCode::UNAUTHORIZED)?;

        let is_parent = parent_to_player::Entity::find()
            .filter(parent_to_player::Column::ParentId.eq(parent_id))
            .filter(parent_to_player::Column::PlayerId.eq(player_id))
            .one(&state.db)
            .await
            .log_err(StatusCode::INTERNAL_SERVER_ERROR)?
            .is_some();

        let is_treasurer = if !is_parent {
            let team_ids: Vec<i64> = team_to_player::Entity::find()
                .filter(team_to_player::Column::PlayerId.eq(player_id))
                .all(&state.db)
                .await
                .log_err(StatusCode::INTERNAL_SERVER_ERROR)?
                .into_iter()
                .map(|r| r.team_id)
                .collect();

            team_to_treasurer::Entity::find()
                .filter(team_to_treasurer::Column::ParentId.eq(parent_id))
                .filter(team_to_treasurer::Column::TeamId.is_in(team_ids))
                .one(&state.db)
                .await
                .log_err(StatusCode::INTERNAL_SERVER_ERROR)?
                .is_some()
        } else {
            false
        };

        if !is_parent && !is_treasurer {
            return Err(StatusCode::FORBIDDEN);
        }
    }

    let player = player::Entity::find_by_id(player_id)
        .one(&state.db)
        .await
        .log_err(StatusCode::INTERNAL_SERVER_ERROR)?
        .ok_or(StatusCode::NOT_FOUND)?;
    Ok(Json(player))
}
