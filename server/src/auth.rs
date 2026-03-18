use axum::http::StatusCode;
use jsonwebtoken::{encode, EncodingKey, Header};
use serde::{Deserialize, Serialize};

const JWT_SECRET: &[u8] = b"dev-secret-do-not-use-in-production";

#[derive(Debug, Serialize, Deserialize)]
pub struct Claims {
    pub sub: String,
    pub email: String,
    pub exp: usize,
}

pub fn create_token(parent_id: i64, email: &str) -> Result<String, StatusCode> {
    let exp = jsonwebtoken::get_current_timestamp() as usize + 24 * 60 * 60;
    let claims = Claims {
        sub: parent_id.to_string(),
        email: email.to_owned(),
        exp,
    };
    encode(&Header::default(), &claims, &EncodingKey::from_secret(JWT_SECRET))
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)
}
