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

    parent::Entity::find_by_id(parent_id)
        .one(&state.db)
        .await
        .inspect_err(|e| error!("{e:?}"))
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
        .ok_or(StatusCode::NOT_FOUND)?;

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

#[cfg(test)]
mod tests {
    use assert_unordered::assert_eq_unordered;
    use axum_test::TestServer;
    use rstest::rstest;
    use serde_json::json;

    use crate::entities::team;
    use crate::test_utils::server;

    async fn login(server: &TestServer, email: &str) -> String {
        let resp = server
            .post("/api/auth/login")
            .json(&json!({"email": email, "password": "password123"}))
            .await;
        resp.json::<serde_json::Value>()["token"]
            .as_str()
            .unwrap()
            .to_string()
    }

    #[rstest]
    #[tokio::test]
    async fn returns_teams_for_own_parent(#[future] server: TestServer) {
        let server = server.await;
        let token = login(&server, "carlos.vieira@email.com").await;
        let teams: Vec<team::Model> = server
            .get("/api/parents/1/teams")
            .authorization_bearer(&token)
            .await
            .json();
        let names: Vec<&str> = teams.iter().map(|t| t.name.as_str()).collect();
        assert_eq_unordered!(names, vec!["Lightning", "Thunder", "Storm"]);
    }

    #[rstest]
    #[tokio::test]
    async fn admin_can_view_other_parents_teams(#[future] server: TestServer) {
        let server = server.await;
        let token = login(&server, "carlos.vieira@email.com").await;
        // Mike Morgan (id=3) -> Alex Morgan on Lightning
        let teams: Vec<team::Model> = server
            .get("/api/parents/3/teams")
            .authorization_bearer(&token)
            .await
            .json();
        let names: Vec<&str> = teams.iter().map(|t| t.name.as_str()).collect();
        assert_eq!(names, vec!["Lightning"]);
    }

    #[rstest]
    #[tokio::test]
    async fn non_admin_cannot_view_other_parents_teams(#[future] server: TestServer) {
        let server = server.await;
        // Mike Morgan (id=3, not admin) trying to view Carlos's teams
        let token = login(&server, "mike.morgan@email.com").await;
        server
            .get("/api/parents/1/teams")
            .authorization_bearer(&token)
            .await
            .assert_status_forbidden();
    }

    #[rstest]
    #[tokio::test]
    async fn nonexistent_parent_returns_404(#[future] server: TestServer) {
        let server = server.await;
        let token = login(&server, "carlos.vieira@email.com").await;
        server
            .get("/api/parents/999/teams")
            .authorization_bearer(&token)
            .await
            .assert_status_not_found();
    }

    #[rstest]
    #[tokio::test]
    async fn unauthenticated_returns_401(#[future] server: TestServer) {
        let server = server.await;
        server
            .get("/api/parents/1/teams")
            .await
            .assert_status_unauthorized();
    }
}
