use axum::{
    extract::Request,
    http::{HeaderMap, StatusCode},
    middleware::Next,
    response::Response,
};
use jsonwebtoken::{decode, encode, DecodingKey, EncodingKey, Header, Validation};
use serde::{Deserialize, Serialize};

use crate::error::AppError;

const JWT_SECRET: &[u8] = b"dev-secret-do-not-use-in-production";

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Claims {
    pub sub: i64,
    pub email: String,
    pub is_admin: bool,
    pub treasurer_team_ids: Vec<i64>,
    pub exp: usize,
}

pub fn create_token(
    parent_id: i64,
    email: &str,
    is_admin: bool,
    treasurer_team_ids: Vec<i64>,
) -> Result<String, AppError> {
    let exp = jsonwebtoken::get_current_timestamp() as usize + 24 * 60 * 60;
    let claims = Claims {
        sub: parent_id,
        email: email.to_owned(),
        is_admin,
        treasurer_team_ids,
        exp,
    };
    encode(
        &Header::default(),
        &claims,
        &EncodingKey::from_secret(JWT_SECRET),
    )
    .map_err(|e| AppError::Internal(Box::new(e)))
}

pub fn validate_token_str(token: &str) -> Result<Claims, StatusCode> {
    decode::<Claims>(
        token,
        &DecodingKey::from_secret(JWT_SECRET),
        &Validation::default(),
    )
    .map(|data| data.claims)
    .map_err(|_| StatusCode::UNAUTHORIZED)
}

fn validate_token(headers: &HeaderMap) -> Result<Claims, StatusCode> {
    let token = headers
        .get("Authorization")
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.strip_prefix("Bearer "))
        .ok_or(StatusCode::UNAUTHORIZED)?;

    validate_token_str(token)
}

pub async fn auth_middleware(mut request: Request, next: Next) -> Result<Response, StatusCode> {
    let claims = validate_token(request.headers())?;
    request.extensions_mut().insert(claims);
    Ok(next.run(request).await)
}
