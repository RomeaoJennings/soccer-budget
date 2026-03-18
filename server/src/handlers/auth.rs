use argon2::{Argon2, PasswordHash, PasswordVerifier};
use axum::{extract::State, http::StatusCode, Json};
use sea_orm::{ColumnTrait, EntityTrait, QueryFilter};
use serde::{Deserialize, Serialize};

use crate::{
    auth::create_token,
    entities::{parent, team_to_treasurer},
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

#[cfg(test)]
mod tests {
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
        let mut team_ids = claims.treasurer_team_ids;
        team_ids.sort();
        assert_eq!(team_ids, vec![1, 3]);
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
}
