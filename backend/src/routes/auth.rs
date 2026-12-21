use axum::{extract::State, Json};
use serde::{Deserialize, Serialize};

use crate::{
    auth::{issue_token, verify_admin_credentials, AdminUser},
    error::AppError,
    AppState,
};

#[derive(Debug, Deserialize)]
pub struct LoginRequest {
    pub username: String,
    pub password: String,
}

#[derive(Debug, Serialize)]
pub struct LoginResponse {
    pub token: String,
    pub username: String,
    pub expires_at: usize,
}

#[derive(Debug, Serialize)]
pub struct MeResponse {
    pub username: String,
}

pub async fn login(
    State(state): State<AppState>,
    Json(req): Json<LoginRequest>,
) -> Result<Json<LoginResponse>, AppError> {
    if !verify_admin_credentials(&state.config, &req.username, &req.password) {
        return Err(AppError::unauthorized("用户名或密码错误"));
    }
    let (token, expires_at) = issue_token(&state.config, &state.config.admin_username)?;
    Ok(Json(LoginResponse {
        token,
        username: state.config.admin_username.clone(),
        expires_at,
    }))
}

pub async fn me(user: AdminUser) -> Json<MeResponse> {
    Json(MeResponse {
        username: user.username,
    })
}
