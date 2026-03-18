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

#[cfg(test)]
mod tests {
    use axum_test::TestServer;
    use rstest::rstest;
    use serde_json::json;

    use crate::entities::player;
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

    // list_players

    #[rstest]
    #[tokio::test]
    async fn admin_can_list_players(#[future] server: TestServer) {
        let server = server.await;
        let token = login(&server, "carlos.vieira@email.com").await;
        let players: Vec<player::Model> = server
            .get("/api/players")
            .authorization_bearer(&token)
            .await
            .json();
        assert_eq!(players.len(), 10);
    }

    #[rstest]
    #[tokio::test]
    async fn non_admin_cannot_list_players(#[future] server: TestServer) {
        let server = server.await;
        let token = login(&server, "mike.morgan@email.com").await;
        server
            .get("/api/players")
            .authorization_bearer(&token)
            .await
            .assert_status_forbidden();
    }

    #[rstest]
    #[tokio::test]
    async fn list_players_unauthenticated_returns_401(#[future] server: TestServer) {
        let server = server.await;
        server.get("/api/players").await.assert_status_unauthorized();
    }

    // get_player

    #[rstest]
    #[tokio::test]
    async fn admin_can_view_any_player(#[future] server: TestServer) {
        let server = server.await;
        let token = login(&server, "carlos.vieira@email.com").await;
        let player: player::Model = server
            .get("/api/players/9")
            .authorization_bearer(&token)
            .await
            .json();
        assert_eq!(player.first_name, "Alexandra");
    }

    #[rstest]
    #[tokio::test]
    async fn parent_can_view_own_child(#[future] server: TestServer) {
        let server = server.await;
        // Mike Morgan (parent 3) -> Alex Morgan (player 2)
        let token = login(&server, "mike.morgan@email.com").await;
        let player: player::Model = server
            .get("/api/players/2")
            .authorization_bearer(&token)
            .await
            .json();
        assert_eq!(player.first_name, "Alex");
    }

    #[rstest]
    #[tokio::test]
    async fn treasurer_can_view_player_on_team(#[future] server: TestServer) {
        let server = server.await;
        // Linda Hegerberg (parent 6) is treasurer of Thunder
        // Wendie Renard (player 5) is on Thunder but NOT Linda's child
        let token = login(&server, "linda.hegerberg@email.com").await;
        let player: player::Model = server
            .get("/api/players/5")
            .authorization_bearer(&token)
            .await
            .json();
        assert_eq!(player.first_name, "Wendie");
    }

    #[rstest]
    #[tokio::test]
    async fn non_admin_cannot_view_unrelated_player(#[future] server: TestServer) {
        let server = server.await;
        // Mike Morgan has no connection to Ada Hegerberg (player 4, Thunder)
        let token = login(&server, "mike.morgan@email.com").await;
        server
            .get("/api/players/4")
            .authorization_bearer(&token)
            .await
            .assert_status_forbidden();
    }

    #[rstest]
    #[tokio::test]
    async fn nonexistent_player_returns_404(#[future] server: TestServer) {
        let server = server.await;
        let token = login(&server, "carlos.vieira@email.com").await;
        server
            .get("/api/players/999")
            .authorization_bearer(&token)
            .await
            .assert_status_not_found();
    }

    #[rstest]
    #[tokio::test]
    async fn get_player_unauthenticated_returns_401(#[future] server: TestServer) {
        let server = server.await;
        server
            .get("/api/players/1")
            .await
            .assert_status_unauthorized();
    }
}
