use axum::{
    extract::{Path, State},
    http::StatusCode,
    Extension, Json,
};
use sea_orm::{ActiveModelTrait, ColumnTrait, EntityTrait, QueryFilter, Set};
use serde::{Deserialize, Serialize};
use tracing::error;

use crate::{
    auth::Claims,
    entities::{budget, budget_line_item, budget_to_player, parent_to_player},
    AppState,
};

#[derive(Deserialize)]
pub struct LineItemRequest {
    pub description: String,
    pub cost_cents: i64,
}

#[derive(Deserialize)]
pub struct CreateBudgetRequest {
    pub name: String,
    pub line_items: Vec<LineItemRequest>,
    pub player_ids: Vec<i64>,
}

#[derive(Serialize)]
pub struct BudgetResponse {
    pub id: i64,
    pub team_id: i64,
    pub name: String,
    pub line_items: Vec<LineItemResponse>,
    pub player_ids: Vec<i64>,
}

#[derive(Serialize)]
pub struct LineItemResponse {
    pub id: i64,
    pub description: String,
    pub cost_cents: i64,
}

pub async fn create_budget(
    Extension(claims): Extension<Claims>,
    State(state): State<AppState>,
    Path(team_id): Path<i64>,
    Json(req): Json<CreateBudgetRequest>,
) -> Result<(StatusCode, Json<BudgetResponse>), StatusCode> {
    if !claims.is_admin && !claims.treasurer_team_ids.contains(&team_id) {
        return Err(StatusCode::FORBIDDEN);
    }

    let new_budget = budget::ActiveModel {
        team_id: Set(team_id),
        name: Set(req.name),
        ..Default::default()
    };
    let inserted = new_budget
        .insert(&state.db)
        .await
        .inspect_err(|e| error!("{e:?}"))
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    let mut line_items = Vec::new();
    for item in req.line_items {
        let li = budget_line_item::ActiveModel {
            budget_id: Set(inserted.id),
            description: Set(item.description),
            cost_cents: Set(item.cost_cents),
            ..Default::default()
        };
        let inserted_li = li
            .insert(&state.db)
            .await
            .inspect_err(|e| error!("{e:?}"))
            .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
        line_items.push(LineItemResponse {
            id: inserted_li.id,
            description: inserted_li.description,
            cost_cents: inserted_li.cost_cents,
        });
    }

    for player_id in &req.player_ids {
        let bp = budget_to_player::ActiveModel {
            budget_id: Set(inserted.id),
            player_id: Set(*player_id),
        };
        bp.insert(&state.db)
            .await
            .inspect_err(|e| error!("{e:?}"))
            .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    }

    Ok((
        StatusCode::CREATED,
        Json(BudgetResponse {
            id: inserted.id,
            team_id: inserted.team_id,
            name: inserted.name,
            line_items,
            player_ids: req.player_ids,
        }),
    ))
}

pub async fn list_team_budgets(
    Extension(claims): Extension<Claims>,
    State(state): State<AppState>,
    Path(team_id): Path<i64>,
) -> Result<Json<Vec<BudgetResponse>>, StatusCode> {
    let parent_id: i64 = claims.sub.parse().map_err(|_| StatusCode::UNAUTHORIZED)?;
    let is_treasurer = claims.treasurer_team_ids.contains(&team_id);

    if !claims.is_admin && !is_treasurer {
        // Non-treasurer parent: find their player IDs to filter budgets
        let player_ids: Vec<i64> = parent_to_player::Entity::find()
            .filter(parent_to_player::Column::ParentId.eq(parent_id))
            .all(&state.db)
            .await
            .inspect_err(|e| error!("{e:?}"))
            .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
            .into_iter()
            .map(|r| r.player_id)
            .collect();

        let budget_ids: Vec<i64> = budget_to_player::Entity::find()
            .filter(budget_to_player::Column::PlayerId.is_in(player_ids))
            .all(&state.db)
            .await
            .inspect_err(|e| error!("{e:?}"))
            .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
            .into_iter()
            .map(|r| r.budget_id)
            .collect();

        let budgets = budget::Entity::find()
            .filter(budget::Column::TeamId.eq(team_id))
            .filter(budget::Column::Id.is_in(budget_ids))
            .all(&state.db)
            .await
            .inspect_err(|e| error!("{e:?}"))
            .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

        return build_budget_responses(&state, budgets).await;
    }

    // Admin or treasurer: see all budgets for the team
    let budgets = budget::Entity::find()
        .filter(budget::Column::TeamId.eq(team_id))
        .all(&state.db)
        .await
        .inspect_err(|e| error!("{e:?}"))
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    build_budget_responses(&state, budgets).await
}

async fn build_budget_responses(
    state: &AppState,
    budgets: Vec<budget::Model>,
) -> Result<Json<Vec<BudgetResponse>>, StatusCode> {
    let mut responses = Vec::new();
    for b in budgets {
        let items = budget_line_item::Entity::find()
            .filter(budget_line_item::Column::BudgetId.eq(b.id))
            .all(&state.db)
            .await
            .inspect_err(|e| error!("{e:?}"))
            .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

        let players = budget_to_player::Entity::find()
            .filter(budget_to_player::Column::BudgetId.eq(b.id))
            .all(&state.db)
            .await
            .inspect_err(|e| error!("{e:?}"))
            .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

        responses.push(BudgetResponse {
            id: b.id,
            team_id: b.team_id,
            name: b.name,
            line_items: items
                .into_iter()
                .map(|li| LineItemResponse {
                    id: li.id,
                    description: li.description,
                    cost_cents: li.cost_cents,
                })
                .collect(),
            player_ids: players.into_iter().map(|p| p.player_id).collect(),
        });
    }
    Ok(Json(responses))
}
