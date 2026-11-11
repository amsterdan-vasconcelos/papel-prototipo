use super::super::AuthState;
use crate::error::ApiError;
use api_contract::{LoginUser, SessionResponse, User as UserDto};
use axum::{
    Json,
    extract::State,
    http::{HeaderMap, StatusCode},
};
use std::sync::Arc;

#[utoipa::path(post, path = "/api/v1/auth/login", request_body = LoginUser, responses((status = 200, body = SessionResponse), (status = 401, body = api_contract::ApiError)), operation_id = "post_api_v1_auth_login")]
pub(crate) async fn login(
    State(state): State<Arc<AuthState>>,
    Json(body): Json<LoginUser>,
) -> Result<Json<SessionResponse>, ApiError> {
    let (user, token, expires_at) =
        crate::features::auth::app::usecases::login(state.repo.as_ref(), body.email, body.password)
            .await
            .map_err(map_error)?;
    Ok(Json(SessionResponse {
        token,
        expires_at,
        user: user.into(),
    }))
}

#[utoipa::path(get, path = "/api/v1/auth/me", responses((status = 200, body = UserDto), (status = 401, body = api_contract::ApiError)), operation_id = "get_api_v1_auth_me")]
pub(crate) async fn me(
    State(state): State<Arc<AuthState>>,
    headers: HeaderMap,
) -> Result<Json<UserDto>, ApiError> {
    let token = bearer(&headers).ok_or_else(|| ApiError::Unauthorized)?;
    let user = crate::features::auth::app::usecases::current_user(state.repo.as_ref(), &token)
        .await
        .map_err(ApiError::Internal)?
        .ok_or(ApiError::Unauthorized)?;
    Ok(Json(user.into()))
}

#[utoipa::path(post, path = "/api/v1/auth/logout", responses((status = 204), (status = 401, body = api_contract::ApiError)), operation_id = "post_api_v1_auth_logout")]
pub(crate) async fn logout(
    State(state): State<Arc<AuthState>>,
    headers: HeaderMap,
) -> Result<StatusCode, ApiError> {
    let token = bearer(&headers).ok_or(ApiError::Unauthorized)?;
    crate::features::auth::app::usecases::logout(state.repo.as_ref(), &token)
        .await
        .map_err(ApiError::Internal)?;
    Ok(StatusCode::NO_CONTENT)
}

fn bearer(headers: &HeaderMap) -> Option<String> {
    headers
        .get(axum::http::header::AUTHORIZATION)?
        .to_str()
        .ok()?
        .strip_prefix("Bearer ")
        .map(str::to_owned)
}
fn map_error(error: anyhow::Error) -> ApiError {
    let message = error.to_string();
    if message.contains("senha inválidos") || message.contains("confirme seu email") {
        ApiError::Unauthorized
    } else if message.contains("email inválido") {
        ApiError::Validation(message)
    } else {
        ApiError::Internal(error)
    }
}
