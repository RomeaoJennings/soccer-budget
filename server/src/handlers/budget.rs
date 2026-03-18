use axum::{
    extract::{Path, State},
    http::StatusCode,
    Extension, Json,
};
use sea_orm::{ActiveModelTrait, ColumnTrait, EntityTrait, QueryFilter, Set, TransactionTrait};
use serde::{Deserialize, Serialize};

use crate::{
    auth::Claims,
    entities::{budget, budget_line_item, budget_to_player, parent_to_player},
    log_err::LogErr,
    AppState,
};

#[derive(Deserialize)]
pub struct LineItemSpec {
    pub description: String,
    pub cost_cents: i64,
}

#[derive(Deserialize)]
pub struct BudgetSpec {
    pub name: String,
    pub line_items: Vec<LineItemSpec>,
    pub player_ids: Vec<i64>,
}

#[derive(Serialize, Deserialize)]
pub struct Budget {
    pub id: i64,
    pub team_id: i64,
    pub name: String,
    pub line_items: Vec<LineItem>,
    pub player_ids: Vec<i64>,
}

#[derive(Serialize, Deserialize)]
pub struct LineItem {
    pub id: i64,
    pub description: String,
    pub cost_cents: i64,
}

pub async fn create_budget(
    Extension(claims): Extension<Claims>,
    State(state): State<AppState>,
    Path(team_id): Path<i64>,
    Json(spec): Json<BudgetSpec>,
) -> Result<(StatusCode, Json<Budget>), StatusCode> {
    if !claims.is_admin && !claims.treasurer_team_ids.contains(&team_id) {
        return Err(StatusCode::FORBIDDEN);
    }

    let txn = state.db.begin().await.log_err(StatusCode::INTERNAL_SERVER_ERROR)?;

    let new_budget = budget::ActiveModel {
        team_id: Set(team_id),
        name: Set(spec.name),
        ..Default::default()
    };
    let inserted = new_budget
        .insert(&txn)
        .await
        .log_err(StatusCode::INTERNAL_SERVER_ERROR)?;

    let mut line_items = Vec::new();
    for item in spec.line_items {
        let li = budget_line_item::ActiveModel {
            budget_id: Set(inserted.id),
            description: Set(item.description),
            cost_cents: Set(item.cost_cents),
            ..Default::default()
        };
        let inserted_li = li
            .insert(&txn)
            .await
            .log_err(StatusCode::INTERNAL_SERVER_ERROR)?;
        line_items.push(LineItem {
            id: inserted_li.id,
            description: inserted_li.description,
            cost_cents: inserted_li.cost_cents,
        });
    }

    for player_id in &spec.player_ids {
        let bp = budget_to_player::ActiveModel {
            budget_id: Set(inserted.id),
            player_id: Set(*player_id),
        };
        bp.insert(&txn)
            .await
            .log_err(StatusCode::INTERNAL_SERVER_ERROR)?;
    }

    txn.commit().await.log_err(StatusCode::INTERNAL_SERVER_ERROR)?;

    Ok((
        StatusCode::CREATED,
        Json(Budget {
            id: inserted.id,
            team_id: inserted.team_id,
            name: inserted.name,
            line_items,
            player_ids: spec.player_ids,
        }),
    ))
}

pub async fn list_team_budgets(
    Extension(claims): Extension<Claims>,
    State(state): State<AppState>,
    Path(team_id): Path<i64>,
) -> Result<Json<Vec<Budget>>, StatusCode> {
    let parent_id = claims.sub;
    let is_treasurer = claims.treasurer_team_ids.contains(&team_id);

    if !claims.is_admin && !is_treasurer {
        let player_ids: Vec<i64> = parent_to_player::Entity::find()
            .filter(parent_to_player::Column::ParentId.eq(parent_id))
            .all(&state.db)
            .await
            .log_err(StatusCode::INTERNAL_SERVER_ERROR)?
            .into_iter()
            .map(|r| r.player_id)
            .collect();

        let budget_ids: Vec<i64> = budget_to_player::Entity::find()
            .filter(budget_to_player::Column::PlayerId.is_in(player_ids))
            .all(&state.db)
            .await
            .log_err(StatusCode::INTERNAL_SERVER_ERROR)?
            .into_iter()
            .map(|r| r.budget_id)
            .collect();

        let budgets = budget::Entity::find()
            .filter(budget::Column::TeamId.eq(team_id))
            .filter(budget::Column::Id.is_in(budget_ids))
            .all(&state.db)
            .await
            .log_err(StatusCode::INTERNAL_SERVER_ERROR)?;

        return build_budgets(&state, budgets).await;
    }

    let budgets = budget::Entity::find()
        .filter(budget::Column::TeamId.eq(team_id))
        .all(&state.db)
        .await
        .log_err(StatusCode::INTERNAL_SERVER_ERROR)?;

    build_budgets(&state, budgets).await
}

async fn build_budgets(
    state: &AppState,
    budgets: Vec<budget::Model>,
) -> Result<Json<Vec<Budget>>, StatusCode> {
    let mut results = Vec::new();
    for b in budgets {
        let items = budget_line_item::Entity::find()
            .filter(budget_line_item::Column::BudgetId.eq(b.id))
            .all(&state.db)
            .await
            .log_err(StatusCode::INTERNAL_SERVER_ERROR)?;

        let players = budget_to_player::Entity::find()
            .filter(budget_to_player::Column::BudgetId.eq(b.id))
            .all(&state.db)
            .await
            .log_err(StatusCode::INTERNAL_SERVER_ERROR)?;

        results.push(Budget {
            id: b.id,
            team_id: b.team_id,
            name: b.name,
            line_items: items
                .into_iter()
                .map(|li| LineItem {
                    id: li.id,
                    description: li.description,
                    cost_cents: li.cost_cents,
                })
                .collect(),
            player_ids: players.into_iter().map(|p| p.player_id).collect(),
        });
    }
    Ok(Json(results))
}

#[cfg(test)]
mod tests {
    use axum_test::TestServer;
    use rstest::rstest;
    use serde_json::json;

    use super::Budget;
    use crate::test_utils::{login, server};

    fn budget_payload(player_ids: Vec<i64>) -> serde_json::Value {
        json!({
            "name": "Spring Season",
            "line_items": [
                {"description": "Jerseys", "cost_cents": 5000},
                {"description": "Field rental", "cost_cents": 3000}
            ],
            "player_ids": player_ids
        })
    }

    // create_budget

    #[rstest]
    #[tokio::test]
    async fn admin_can_create_budget(#[future] server: TestServer) {
        let server = server.await;
        let token = login(&server, "carlos.vieira@email.com").await;
        let resp = server
            .post("/api/teams/2/budgets")
            .authorization_bearer(&token)
            .json(&budget_payload(vec![1, 4]))
            .await;
        resp.assert_status(axum::http::StatusCode::CREATED);
        let budget: Budget = resp.json();
        assert_eq!(budget.team_id, 2);
        assert_eq!(budget.name, "Spring Season");
        assert_eq!(budget.line_items.len(), 2);
        assert_eq!(budget.line_items[0].description, "Jerseys");
        assert_eq!(budget.line_items[0].cost_cents, 5000);
        assert_eq!(budget.player_ids, vec![1, 4]);
    }

    #[rstest]
    #[tokio::test]
    async fn treasurer_can_create_budget(#[future] server: TestServer) {
        let server = server.await;
        // Linda is treasurer of Thunder (team 2)
        let token = login(&server, "linda.hegerberg@email.com").await;
        let resp = server
            .post("/api/teams/2/budgets")
            .authorization_bearer(&token)
            .json(&budget_payload(vec![4]))
            .await;
        resp.assert_status(axum::http::StatusCode::CREATED);
    }

    #[rstest]
    #[tokio::test]
    async fn non_treasurer_cannot_create_budget(#[future] server: TestServer) {
        let server = server.await;
        // Mike Morgan is not treasurer of any team
        let token = login(&server, "mike.morgan@email.com").await;
        server
            .post("/api/teams/1/budgets")
            .authorization_bearer(&token)
            .json(&budget_payload(vec![2]))
            .await
            .assert_status_forbidden();
    }

    #[rstest]
    #[tokio::test]
    async fn create_budget_unauthenticated_returns_401(#[future] server: TestServer) {
        let server = server.await;
        server
            .post("/api/teams/1/budgets")
            .json(&budget_payload(vec![1]))
            .await
            .assert_status_unauthorized();
    }

    // list_team_budgets

    #[rstest]
    #[tokio::test]
    async fn admin_sees_all_team_budgets(#[future] server: TestServer) {
        let server = server.await;
        let token = login(&server, "carlos.vieira@email.com").await;
        // Create two budgets on Lightning: one for Marta(1), one for Alex Morgan(2)
        server
            .post("/api/teams/1/budgets")
            .authorization_bearer(&token)
            .json(&json!({"name": "B1", "line_items": [], "player_ids": [1]}))
            .await;
        server
            .post("/api/teams/1/budgets")
            .authorization_bearer(&token)
            .json(&json!({"name": "B2", "line_items": [], "player_ids": [2]}))
            .await;

        let budgets: Vec<Budget> = server
            .get("/api/teams/1/budgets")
            .authorization_bearer(&token)
            .await
            .json();
        assert_eq!(budgets.len(), 2);
    }

    #[rstest]
    #[tokio::test]
    async fn treasurer_sees_all_team_budgets(#[future] server: TestServer) {
        let server = server.await;
        let admin_token = login(&server, "carlos.vieira@email.com").await;
        // Create two budgets on Thunder (team 2)
        server
            .post("/api/teams/2/budgets")
            .authorization_bearer(&admin_token)
            .json(&json!({"name": "B1", "line_items": [], "player_ids": [1]}))
            .await;
        server
            .post("/api/teams/2/budgets")
            .authorization_bearer(&admin_token)
            .json(&json!({"name": "B2", "line_items": [], "player_ids": [4]}))
            .await;

        // Linda is treasurer of Thunder
        let token = login(&server, "linda.hegerberg@email.com").await;
        let budgets: Vec<Budget> = server
            .get("/api/teams/2/budgets")
            .authorization_bearer(&token)
            .await
            .json();
        assert_eq!(budgets.len(), 2);
    }

    #[rstest]
    #[tokio::test]
    async fn parent_sees_only_budgets_with_their_children(#[future] server: TestServer) {
        let server = server.await;
        let admin_token = login(&server, "carlos.vieira@email.com").await;
        // Create two budgets on Lightning: one with Marta(1), one with Alex Morgan(2)
        server
            .post("/api/teams/1/budgets")
            .authorization_bearer(&admin_token)
            .json(&json!({"name": "Marta budget", "line_items": [], "player_ids": [1]}))
            .await;
        server
            .post("/api/teams/1/budgets")
            .authorization_bearer(&admin_token)
            .json(&json!({"name": "Alex budget", "line_items": [], "player_ids": [2]}))
            .await;

        // Mike Morgan is parent of Alex Morgan(2) only
        let token = login(&server, "mike.morgan@email.com").await;
        let budgets: Vec<Budget> = server
            .get("/api/teams/1/budgets")
            .authorization_bearer(&token)
            .await
            .json();
        assert_eq!(budgets.len(), 1);
        assert_eq!(budgets[0].name, "Alex budget");
    }

    #[rstest]
    #[tokio::test]
    async fn unrelated_parent_sees_no_budgets(#[future] server: TestServer) {
        let server = server.await;
        let admin_token = login(&server, "carlos.vieira@email.com").await;
        // Create budget on Storm (team 3) for Lucy Bronze(6)
        server
            .post("/api/teams/3/budgets")
            .authorization_bearer(&admin_token)
            .json(&json!({"name": "Storm budget", "line_items": [], "player_ids": [6]}))
            .await;

        // Mike Morgan has no children on Storm
        let token = login(&server, "mike.morgan@email.com").await;
        let budgets: Vec<Budget> = server
            .get("/api/teams/3/budgets")
            .authorization_bearer(&token)
            .await
            .json();
        assert!(budgets.is_empty());
    }

    #[rstest]
    #[tokio::test]
    async fn list_budgets_unauthenticated_returns_401(#[future] server: TestServer) {
        let server = server.await;
        server
            .get("/api/teams/1/budgets")
            .await
            .assert_status_unauthorized();
    }
}
