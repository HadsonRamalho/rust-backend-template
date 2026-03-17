use std::env;

use crate::infrastructure::web::{error::ApiError, jwt::{Claims, UserAuthInfo}};
use axum::{Json, body::Body, extract::Request, middleware::Next, response::Response};
use dotenvy::dotenv;
use hyper::{HeaderMap, StatusCode};
use jsonwebtoken::{decode, encode, DecodingKey, EncodingKey, Header, Validation};

pub async fn jwt_auth(
    headers: HeaderMap,
    req: Request<Body>,
    next: Next,
) -> Result<Response, (StatusCode, Json<String>)> {
    let _ = extract_claims_from_header(&headers).await?;
    Ok(next.run(req).await)
}

pub async fn extract_claims_from_header(
    headers: &HeaderMap,
) -> Result<(String, Claims), (StatusCode, Json<String>)> {
    dotenv().ok();
    let secret = env::var("JWT_SECRET").map_err(|_| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(ApiError::Internal("JWT_SECRET not set".to_string()).to_string()),
        )
    })?;

    let auth_header = headers
        .get("Authorization")
        .and_then(|h| h.to_str().ok())
        .ok_or((
            StatusCode::UNAUTHORIZED,
            Json(ApiError::MissingToken.to_string()),
        ))?;

    if !auth_header.starts_with("Bearer ") {
        return Err((
            StatusCode::UNAUTHORIZED,
            Json(ApiError::InvalidToken.to_string()),
        ));
    }

    let token = &auth_header[7..];

    let token_data = decode::<Claims>(
        token,
        &DecodingKey::from_secret(secret.as_ref()),
        &Validation::default(),
    )
    .map_err(|e| {
        (
            StatusCode::UNAUTHORIZED,
            Json(ApiError::InvalidTokenFormat(e.to_string()).to_string()),
        )
    })?;

    Ok((token.to_string(), token_data.claims))
}

pub fn generate_jwt(user: UserAuthInfo) -> Result<String, (StatusCode, Json<String>)> {
    dotenv().ok();
    let secret = env::var("JWT_SECRET").map_err(|_| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(ApiError::Internal("JWT_SECRET not set".to_string()).to_string()),
        )
    })?;

    let expiration = chrono::Utc::now()
        .checked_add_signed(chrono::Duration::hours(24))
        .expect("valid timestamp")
        .timestamp();

    let claims = Claims {
        id: user.id,
        public_id: user.public_id,
        user_type: user.user_type,
        email: user.email,
        exp: expiration as usize,
    };

    match encode(
        &Header::default(),
        &claims,
        &EncodingKey::from_secret(secret.as_ref()),
    ) {
        Ok(token) => Ok(token),
        Err(e) => Err((
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(ApiError::CreateToken(e.to_string()).to_string()),
        )),
    }
}
