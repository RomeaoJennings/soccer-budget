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
    entities::{invite_token, parent, parent_to_player, team, team_to_player},
    AppState,
};

#[derive(Deserialize)]
pub struct CreateParentSpec {
    pub first_name: String,
    pub last_name: String,
    pub phone: String,
    pub email: String,
}

#[derive(Serialize)]
pub struct Parent {
    pub id: i64,
    pub first_name: String,
    pub last_name: String,
    pub phone: String,
    pub email: String,
    pub is_admin: bool,
}

impl From<parent::Model> for Parent {
    fn from(p: parent::Model) -> Self {
        Self {
            id: p.id,
            first_name: p.first_name,
            last_name: p.last_name,
            phone: p.phone,
            email: p.email,
            is_admin: p.is_admin,
        }
    }
}

#[derive(Serialize)]
pub struct CreateParentResponse {
    #[serde(flatten)]
    pub parent: Parent,
    pub invite_token: String,
}

pub async fn create_parent(
    Extension(claims): Extension<Claims>,
    State(state): State<AppState>,
    Json(spec): Json<CreateParentSpec>,
) -> Result<(StatusCode, Json<CreateParentResponse>), StatusCode> {
    if !claims.is_admin {
        return Err(StatusCode::FORBIDDEN);
    }

    let parent = parent::ActiveModel {
        first_name: Set(spec.first_name),
        last_name: Set(spec.last_name),
        phone: Set(spec.phone),
        email: Set(spec.email),
        password_hash: Set(String::new()),
        is_admin: Set(false),
        ..Default::default()
    }
    .insert(&state.db)
    .await
    .inspect_err(|e| error!("{e:?}"))
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    let token = uuid::Uuid::new_v4().to_string();
    invite_token::ActiveModel {
        parent_id: Set(parent.id),
        token: Set(token.clone()),
        ..Default::default()
    }
    .insert(&state.db)
    .await
    .inspect_err(|e| error!("{e:?}"))
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    Ok((
        StatusCode::CREATED,
        Json(CreateParentResponse {
            parent: parent.into(),
            invite_token: token,
        }),
    ))
}

pub async fn list_parents(
    State(state): State<AppState>,
) -> Result<Json<Vec<Parent>>, StatusCode> {
    let parents = parent::Entity::find()
        .all(&state.db)
        .await
        .inspect_err(|e| error!("{e:?}"))
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    Ok(Json(parents.into_iter().map(Parent::from).collect()))
}

pub async fn get_parent(
    State(state): State<AppState>,
    Path(parent_id): Path<i64>,
) -> Result<Json<Parent>, StatusCode> {
    let parent = parent::Entity::find_by_id(parent_id)
        .one(&state.db)
        .await
        .inspect_err(|e| error!("{e:?}"))
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
        .ok_or(StatusCode::NOT_FOUND)?;
    Ok(Json(parent.into()))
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

    fn admin_token(server: &TestServer) -> impl std::future::Future<Output = String> + '_ {
        login(server, "carlos.vieira@email.com")
    }

    #[rstest]
    #[tokio::test]
    async fn admin_can_create_parent(#[future] server: TestServer) {
        let server = server.await;
        let token = admin_token(&server).await;
        let response = server
            .post("/api/parents")
            .authorization_bearer(&token)
            .json(&json!({
                "first_name": "New",
                "last_name": "Parent",
                "phone": "555-9999",
                "email": "new.parent@email.com"
            }))
            .await;
        response.assert_status(axum::http::StatusCode::CREATED);
        let body: serde_json::Value = response.json();
        assert_eq!(body["first_name"], "New");
        assert_eq!(body["last_name"], "Parent");
        assert_eq!(body["email"], "new.parent@email.com");
        assert!(body["invite_token"].as_str().unwrap().len() > 0);
        assert!(body.get("password_hash").is_none());
    }

    #[rstest]
    #[tokio::test]
    async fn non_admin_cannot_create_parent(#[future] server: TestServer) {
        let server = server.await;
        let token = login(&server, "mike.morgan@email.com").await;
        server
            .post("/api/parents")
            .authorization_bearer(&token)
            .json(&json!({
                "first_name": "New",
                "last_name": "Parent",
                "phone": "555-9999",
                "email": "new.parent@email.com"
            }))
            .await
            .assert_status_forbidden();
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
