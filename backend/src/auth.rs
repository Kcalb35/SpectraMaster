use axum::{
    extract::FromRequestParts,
    http::{header::AUTHORIZATION, request::Parts},
};
use jsonwebtoken::{decode, encode, Algorithm, DecodingKey, EncodingKey, Header, Validation};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::time::{SystemTime, UNIX_EPOCH};
use subtle::ConstantTimeEq;

use crate::{config::Config, error::AppError, AppState};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Claims {
    pub sub: String,
    pub iat: usize,
    pub exp: usize,
}

#[derive(Debug, Clone)]
pub struct AdminUser {
    pub username: String,
}

pub fn verify_admin_credentials(cfg: &Config, username: &str, password: &str) -> bool {
    let Some(expected_password) = cfg.admin_password.as_deref() else {
        return false;
    };

    let expected_user_hash = Sha256::digest(cfg.admin_username.as_bytes());
    let actual_user_hash = Sha256::digest(username.as_bytes());

    let expected_pass_hash = Sha256::digest(expected_password.as_bytes());
    let actual_pass_hash = Sha256::digest(password.as_bytes());

    let user_ok = expected_user_hash.ct_eq(&actual_user_hash);
    let pass_ok = expected_pass_hash.ct_eq(&actual_pass_hash);
    bool::from(user_ok & pass_ok)
}

pub fn issue_token(cfg: &Config, username: &str) -> Result<(String, usize), AppError> {
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|e| AppError::internal(e.to_string()))?
        .as_secs() as usize;
    let ttl_secs = (cfg.jwt_ttl_hours as usize).saturating_mul(3600);
    let exp = now.saturating_add(ttl_secs);

    let claims = Claims {
        sub: username.to_string(),
        iat: now,
        exp,
    };

    let token = encode(
        &Header::new(Algorithm::HS256),
        &claims,
        &EncodingKey::from_secret(cfg.jwt_secret.as_bytes()),
    )
    .map_err(|e| AppError::internal(e.to_string()))?;

    Ok((token, exp))
}

pub fn verify_token(cfg: &Config, token: &str) -> Result<Claims, AppError> {
    let mut validation = Validation::new(Algorithm::HS256);
    validation.validate_exp = true;

    let data = decode::<Claims>(
        token,
        &DecodingKey::from_secret(cfg.jwt_secret.as_bytes()),
        &validation,
    )
    .map_err(|_| AppError::unauthorized("登录已过期或无效，请重新登录"))?;

    Ok(data.claims)
}

impl FromRequestParts<AppState> for AdminUser {
    type Rejection = AppError;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &AppState,
    ) -> Result<Self, Self::Rejection> {
        let auth_header = parts
            .headers
            .get(AUTHORIZATION)
            .and_then(|v| v.to_str().ok())
            .ok_or_else(|| AppError::unauthorized("请先登录"))?;

        let token = auth_header
            .strip_prefix("Bearer ")
            .or_else(|| auth_header.strip_prefix("bearer "))
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .ok_or_else(|| AppError::unauthorized("无效的认证头"))?;

        let claims = verify_token(&state.config, token)?;
        Ok(Self {
            username: claims.sub,
        })
    }
}
