use argon2::password_hash::{rand_core::OsRng, SaltString};
use argon2::{Argon2, PasswordHash, PasswordHasher, PasswordVerifier};
use axum::{extract::State, http::StatusCode, Json};
use sea_orm::{ActiveModelTrait, ColumnTrait, EntityTrait, ModelTrait, QueryFilter, Set};
use serde::{Deserialize, Serialize};

use crate::{
    auth::create_token,
    entities::{invite_token, parent, team_to_treasurer},
    AppState,
};

#[derive(Deserialize)]
pub struct LoginRequest {
    pub email: String,
    pub password: String,
}

#[derive(Serialize, Deserialize)]
pub struct LoginResponse {
    pub token: String,
}

pub async fn login(
    State(state): State<AppState>,
    Json(req): Json<LoginRequest>,
) -> Result<Json<LoginResponse>, StatusCode> {
    let parent = parent::Entity::find()
        .filter(parent::Column::Email.eq(&req.email))
        .one(&state.db)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
        .ok_or(StatusCode::UNAUTHORIZED)?;

    let password = req.password.clone();
    let hash_string = parent.password_hash.clone();
    tokio::task::spawn_blocking(move || {
        let parsed = PasswordHash::new(&hash_string).unwrap();
        Argon2::default().verify_password(password.as_bytes(), &parsed)
    })
    .await
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
    .map_err(|_| StatusCode::UNAUTHORIZED)?;

    let treasurer_team_ids: Vec<i64> = team_to_treasurer::Entity::find()
        .filter(team_to_treasurer::Column::ParentId.eq(parent.id))
        .all(&state.db)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
        .into_iter()
        .map(|r| r.team_id)
        .collect();

    let token = create_token(
        parent.id,
        &parent.email,
        parent.is_admin,
        treasurer_team_ids,
    )?;
    Ok(Json(LoginResponse { token }))
}

#[derive(Deserialize)]
pub struct RegisterRequest {
    pub email: String,
    pub token: String,
    pub password: String,
}

pub async fn register(
    State(state): State<AppState>,
    Json(req): Json<RegisterRequest>,
) -> Result<StatusCode, StatusCode> {
    let token_record = invite_token::Entity::find()
        .filter(invite_token::Column::Token.eq(&req.token))
        .one(&state.db)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
        .ok_or(StatusCode::UNAUTHORIZED)?;

    let parent = parent::Entity::find_by_id(token_record.parent_id)
        .one(&state.db)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
        .ok_or(StatusCode::UNAUTHORIZED)?;

    if parent.email != req.email {
        return Err(StatusCode::UNAUTHORIZED);
    }

    let password = req.password.clone();
    let hash = tokio::task::spawn_blocking(move || {
        let salt = SaltString::generate(&mut OsRng);
        Argon2::default()
            .hash_password(password.as_bytes(), &salt)
            .unwrap()
            .to_string()
    })
    .await
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    let mut active: parent::ActiveModel = parent.into();
    active.password_hash = Set(hash);
    active
        .update(&state.db)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    token_record
        .delete(&state.db)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    Ok(StatusCode::OK)
}

#[cfg(test)]
mod tests {
    use assert_unordered::assert_eq_unordered;
    use axum_test::TestServer;
    use rstest::rstest;
    use serde_json::json;

    use crate::test_utils::server;

    #[rstest]
    #[tokio::test]
    async fn login_returns_valid_jwt(#[future] server: TestServer) {
        let server = server.await;
        let response = server
            .post("/api/auth/login")
            .json(&json!({"email": "carlos.vieira@email.com", "password": "password123"}))
            .await;
        let body: super::LoginResponse = response.json();
        let claims = crate::auth::validate_token_str(&body.token).unwrap();
        assert_eq!(claims.sub, "1");
        assert_eq!(claims.email, "carlos.vieira@email.com");
        assert!(claims.is_admin);
        assert_eq_unordered!(claims.treasurer_team_ids, vec![1, 3]);
    }

    #[rstest]
    #[tokio::test]
    async fn login_succeeds_with_correct_password(#[future] server: TestServer) {
        let server = server.await;
        let response = server
            .post("/api/auth/login")
            .json(&json!({"email": "carlos.vieira@email.com", "password": "password123"}))
            .await;
        response.assert_status_ok();
    }

    #[rstest]
    #[tokio::test]
    async fn login_fails_with_wrong_password(#[future] server: TestServer) {
        let server = server.await;
        let response = server
            .post("/api/auth/login")
            .json(&json!({"email": "carlos.vieira@email.com", "password": "wrong"}))
            .await;
        response.assert_status_unauthorized();
    }

    #[rstest]
    #[tokio::test]
    async fn login_fails_with_unknown_email(#[future] server: TestServer) {
        let server = server.await;
        let response = server
            .post("/api/auth/login")
            .json(&json!({"email": "nobody@email.com", "password": "password123"}))
            .await;
        response.assert_status_unauthorized();
    }

    async fn admin_token(server: &TestServer) -> String {
        let resp = server
            .post("/api/auth/login")
            .json(&json!({"email": "carlos.vieira@email.com", "password": "password123"}))
            .await;
        resp.json::<serde_json::Value>()["token"]
            .as_str()
            .unwrap()
            .to_string()
    }

    async fn create_parent(server: &TestServer, token: &str) -> serde_json::Value {
        server
            .post("/api/parents")
            .authorization_bearer(token)
            .json(&json!({
                "first_name": "New",
                "last_name": "Parent",
                "phone": "555-9999",
                "email": "new.parent@email.com"
            }))
            .await
            .json()
    }

    #[rstest]
    #[tokio::test]
    async fn register_sets_password_and_allows_login(#[future] server: TestServer) {
        let server = server.await;
        let admin = admin_token(&server).await;
        let body = create_parent(&server, &admin).await;
        let invite = body["invite_token"].as_str().unwrap();

        server
            .post("/api/auth/register")
            .json(&json!({"email": "new.parent@email.com", "token": invite, "password": "mypassword"}))
            .await
            .assert_status_ok();

        server
            .post("/api/auth/login")
            .json(&json!({"email": "new.parent@email.com", "password": "mypassword"}))
            .await
            .assert_status_ok();
    }

    #[rstest]
    #[tokio::test]
    async fn register_fails_with_invalid_token(#[future] server: TestServer) {
        let server = server.await;
        server
            .post("/api/auth/register")
            .json(&json!({"email": "carlos.vieira@email.com", "token": "bad-token", "password": "x"}))
            .await
            .assert_status_unauthorized();
    }

    #[rstest]
    #[tokio::test]
    async fn register_token_cannot_be_reused(#[future] server: TestServer) {
        let server = server.await;
        let admin = admin_token(&server).await;
        let body = create_parent(&server, &admin).await;
        let invite = body["invite_token"].as_str().unwrap();

        server
            .post("/api/auth/register")
            .json(&json!({"email": "new.parent@email.com", "token": invite, "password": "mypassword"}))
            .await
            .assert_status_ok();

        server
            .post("/api/auth/register")
            .json(&json!({"email": "new.parent@email.com", "token": invite, "password": "other"}))
            .await
            .assert_status_unauthorized();
    }
}
