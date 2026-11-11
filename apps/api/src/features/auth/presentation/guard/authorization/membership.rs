use super::super::super::AuthState;
use crate::{error::ApiError, features::auth::domain::User};

pub(super) async fn authorize_invitation_path(
    state: &AuthState,
    parts: &[&str],
    user: &User,
) -> Result<(), ApiError> {
    if parts.get(3) != Some(&"invitations") || parts.len() < 5 {
        return Ok(());
    }
    let exists = state
        .repo
        .is_invitee(parts[4], &user.id)
        .await
        .map_err(ApiError::Internal)?;
    if exists {
        Ok(())
    } else {
        Err(ApiError::NotFound("convite não encontrado".into()))
    }
}

pub(super) async fn check_membership(
    state: &AuthState,
    user: &User,
    workspace: i64,
    write: bool,
    owner_only: bool,
) -> Result<(), ApiError> {
    let role = state
        .repo
        .workspace_role(&user.id, workspace)
        .await
        .map_err(ApiError::Internal)?
        .ok_or(ApiError::NotFound("workspace não encontrado".into()))?;
    if (owner_only && role != "owner") || (write && role == "viewer") {
        return Err(ApiError::Forbidden);
    }
    Ok(())
}
