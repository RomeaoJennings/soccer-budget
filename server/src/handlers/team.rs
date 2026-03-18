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

    // list_teams

    #[rstest]
    #[tokio::test]
    async fn admin_sees_all_teams(#[future] server: TestServer) {
        let server = server.await;
        let token = login(&server, "carlos.vieira@email.com").await;
        let teams: Vec<team::Model> = server
            .get("/api/teams")
            .authorization_bearer(&token)
            .await
            .json();
        let names: Vec<&str> = teams.iter().map(|t| t.name.as_str()).collect();
        assert_eq_unordered!(names, vec!["Lightning", "Thunder", "Storm"]);
    }

    #[rstest]
    #[tokio::test]
    async fn non_admin_sees_only_child_teams(#[future] server: TestServer) {
        let server = server.await;
        // Mike Morgan -> Alex Morgan on Lightning only
        let token = login(&server, "mike.morgan@email.com").await;
        let teams: Vec<team::Model> = server
            .get("/api/teams")
            .authorization_bearer(&token)
            .await
            .json();
        let names: Vec<&str> = teams.iter().map(|t| t.name.as_str()).collect();
        assert_eq!(names, vec!["Lightning"]);
    }

    #[rstest]
    #[tokio::test]
    async fn non_admin_sees_child_and_treasurer_teams(#[future] server: TestServer) {
        let server = server.await;
        // Ana Vieira -> Marta on Lightning+Thunder (no treasurer teams)
        let token = login(&server, "ana.vieira@email.com").await;
        let teams: Vec<team::Model> = server
            .get("/api/teams")
            .authorization_bearer(&token)
            .await
            .json();
        let names: Vec<&str> = teams.iter().map(|t| t.name.as_str()).collect();
        assert_eq_unordered!(names, vec!["Lightning", "Thunder"]);
    }

    #[rstest]
    #[tokio::test]
    async fn list_teams_unauthenticated_returns_401(#[future] server: TestServer) {
        let server = server.await;
        server.get("/api/teams").await.assert_status_unauthorized();
    }

    // get_team

    #[rstest]
    #[tokio::test]
    async fn admin_can_view_any_team(#[future] server: TestServer) {
        let server = server.await;
        let token = login(&server, "carlos.vieira@email.com").await;
        let team: team::Model = server
            .get("/api/teams/2")
            .authorization_bearer(&token)
            .await
            .json();
        assert_eq!(team.name, "Thunder");
    }

    #[rstest]
    #[tokio::test]
    async fn non_admin_can_view_team_with_child(#[future] server: TestServer) {
        let server = server.await;
        // Mike Morgan -> Alex Morgan on Lightning (team 1)
        let token = login(&server, "mike.morgan@email.com").await;
        let team: team::Model = server
            .get("/api/teams/1")
            .authorization_bearer(&token)
            .await
            .json();
        assert_eq!(team.name, "Lightning");
    }

    #[rstest]
    #[tokio::test]
    async fn non_admin_cannot_view_unrelated_team(#[future] server: TestServer) {
        let server = server.await;
        // Mike Morgan has no connection to Storm (team 3)
        let token = login(&server, "mike.morgan@email.com").await;
        server
            .get("/api/teams/3")
            .authorization_bearer(&token)
            .await
            .assert_status_forbidden();
    }

    #[rstest]
    #[tokio::test]
    async fn nonexistent_team_returns_404(#[future] server: TestServer) {
        let server = server.await;
        let token = login(&server, "carlos.vieira@email.com").await;
        server
            .get("/api/teams/999")
            .authorization_bearer(&token)
            .await
            .assert_status_not_found();
    }

    #[rstest]
    #[tokio::test]
    async fn get_team_unauthenticated_returns_401(#[future] server: TestServer) {
        let server = server.await;
        server
            .get("/api/teams/1")
            .await
            .assert_status_unauthorized();
    }
}
