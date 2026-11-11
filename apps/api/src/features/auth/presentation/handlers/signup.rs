use super::super::AuthState;
use crate::error::ApiError;
use api_contract::{RegisterUser, ResendVerification, User as UserDto, VerifyEmail};
use axum::{Json, extract::State, http::StatusCode};
use std::sync::Arc;

#[utoipa::path(post, path = "/api/v1/auth/register", request_body = RegisterUser, responses((status = 202), (status = 400, body = api_contract::ApiError), (status = 409, body = api_contract::ApiError)), operation_id = "post_api_v1_auth_register")]
pub(crate) async fn register(
    State(state): State<Arc<AuthState>>,
    Json(body): Json<RegisterUser>,
) -> Result<StatusCode, ApiError> {
    crate::features::auth::app::usecases::register(
        state.repo.as_ref(),
        state.email.as_ref(),
        body.name,
        body.email,
        body.password,
    )
    .await
    .map_err(map_error)?;
    Ok(StatusCode::ACCEPTED)
}

#[utoipa::path(post, path = "/api/v1/auth/verify-email", request_body = VerifyEmail, responses((status = 200, body = UserDto), (status = 400, body = api_contract::ApiError)), operation_id = "post_api_v1_auth_verify_email")]
pub(crate) async fn verify(
    State(state): State<Arc<AuthState>>,
    Json(body): Json<VerifyEmail>,
) -> Result<Json<UserDto>, ApiError> {
    let user = crate::features::auth::app::usecases::verify(state.repo.as_ref(), body.token)
        .await
        .map_err(map_error)?;
    Ok(Json(user.into()))
}

#[utoipa::path(post, path = "/api/v1/auth/resend-verification", request_body = ResendVerification, responses((status = 202), (status = 400, body = api_contract::ApiError)), operation_id = "post_api_v1_auth_resend_verification")]
pub(crate) async fn resend(
    State(state): State<Arc<AuthState>>,
    Json(body): Json<ResendVerification>,
) -> Result<StatusCode, ApiError> {
    crate::features::auth::app::usecases::resend_verification(
        state.repo.as_ref(),
        state.email.as_ref(),
        body.email,
    )
    .await
    .map_err(map_error)?;
    Ok(StatusCode::ACCEPTED)
}

fn map_error(error: anyhow::Error) -> ApiError {
    eprintln!("[auth] falha no fluxo de cadastro/verificação: {error:#}");
    let message = error.to_string();
    if message.contains("UNIQUE constraint") {
        return ApiError::Conflict("já existe uma conta com esse email".to_owned());
    }
    if message.contains("senha")
        || message.contains("email inválido")
        || message.contains("link inválido")
    {
        return ApiError::Validation(message);
    }
    ApiError::Internal(error)
}
