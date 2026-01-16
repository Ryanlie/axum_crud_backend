use axum::{Json, http::HeaderMap};
use jsonwebtoken::{DecodingKey, EncodingKey, Header, Validation, decode, encode};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use utoipa::ToSchema;

const SECRET: &str = "your-secret-key";

#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct Claims {
    #[schema(example = "john_doe")]
    sub: String,
    #[schema(example = "[\"read\", \"write\"]")]
    permissions: Vec<String>,
    exp: i64,
}

#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct Auth {
    token: String,
    username: String,
}

pub async fn register(Json(payload): Json<Value>) -> Result<Auth, String> {
    let expiration = chrono::Utc::now() + chrono::Duration::hours(1);
    let username = payload
        .get("username")
        .ok_or("Cannot parse field `username`")?
        .to_string();

    let claims = Claims {
        sub: username.clone(),
        exp: expiration.timestamp(),
        permissions: vec!["read".to_string(), format!("write")],
    };

    let token = encode(
        &Header::default(),
        &claims,
        &EncodingKey::from_secret(SECRET.as_ref()),
    )
    .map_err(|e| format!("Cannot sign claims {e}"))?;

    Ok(Auth { token, username })
}

pub async fn authenticate(headers: HeaderMap) -> Result<Claims, String> {
    let auth_header = headers
        .get("Authorization")
        .and_then(|value| value.to_str().ok())
        .ok_or("Missing Authorization header".to_string())?;

    let token = auth_header
        .strip_prefix("Bearer ")
        .ok_or("Invalid Authorization format".to_string())?;

    let token_data = decode::<Claims>(
        token,
        &DecodingKey::from_secret(SECRET.as_ref()),
        &Validation::default(),
    )
    .map_err(|err| match err.kind() {
        jsonwebtoken::errors::ErrorKind::ExpiredSignature => "Token expired".to_string(),
        _ => "Invalid token".to_string(),
    })?;

    Ok(token_data.claims)
}
