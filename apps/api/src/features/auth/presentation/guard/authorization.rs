use super::super::AuthState;
use crate::{error::ApiError, features::auth::domain::User};
use axum::http::Method;
mod membership;
mod resource;
use membership::{authorize_invitation_path, check_membership};
use resource::authorize_resource;

pub(super) fn public(path: &str) -> bool {
    matches!(
        path,
        "/api/v1/auth/register"
            | "/api/v1/auth/verify-email"
            | "/api/v1/auth/resend-verification"
            | "/api/v1/auth/login"
            | "/api/v1/openapi.json"
    )
}

pub(super) async fn authorize_workspace(
    state: &AuthState,
    path: &str,
    method: &Method,
    user: &User,
) -> Result<(), ApiError> {
    let parts = path.trim_matches('/').split('/').collect::<Vec<_>>();
    if parts.get(2) == Some(&"auth") {
        return authorize_invitation_path(state, &parts, user).await;
    }
    if parts.get(2) == Some(&"editing") {
        return authorize_editing(state, &parts, method, user).await;
    }
    if parts.get(2) == Some(&"workspaces") && parts.len() == 3 {
        return Ok(());
    }
    if parts.get(2) == Some(&"workspaces") && parts.len() >= 4 {
        let id = parse_id(parts[3], "workspace não encontrado")?;
        let owner_only = (parts.len() == 4 && *method != Method::GET)
            || (parts.get(4) == Some(&"members") && *method != Method::GET)
            || parts.get(4) == Some(&"invitations")
            || parts.get(4) == Some(&"transfer-ownership");
        return check_membership(state, user, id, method != Method::GET, owner_only).await;
    }
    authorize_resource(state, &parts, method, user).await
}

async fn authorize_editing(
    state: &AuthState,
    parts: &[&str],
    method: &Method,
    user: &User,
) -> Result<(), ApiError> {
    let kind = parts
        .get(3)
        .filter(|kind| ["table", "document"].contains(kind))
        .ok_or_else(|| ApiError::NotFound("arquivo não encontrado".into()))?;
    let id = parse_id(parts.get(4).unwrap_or(&""), "arquivo não encontrado")?;
    let workspace = state
        .repo
        .resource_workspace(kind, id)
        .await
        .map_err(ApiError::Internal)?
        .ok_or_else(|| ApiError::NotFound("arquivo não encontrado".into()))?;
    let owner_only = parts.get(5) == Some(&"interrupt");
    check_membership(state, user, workspace, method != Method::GET, owner_only).await
}

fn parse_id(value: &str, message: &str) -> Result<i64, ApiError> {
    value
        .parse()
        .map_err(|_| ApiError::NotFound(message.to_owned()))
}
