use super::super::super::AuthState;
use crate::{
    error::ApiError,
    features::auth::{app::usecases, domain::User},
};
use api_contract::{CreateInvitation, Invitation, InvitationEntity};
use axum::{
    Extension, Json,
    extract::{Path, State},
    http::StatusCode,
};
use std::sync::Arc;

#[utoipa::path(post, path = "/api/v1/workspaces/{workspace_id}/invitations", params(("workspace_id" = i64, Path)), request_body = CreateInvitation, responses((status = 200, body = InvitationEntity), (status = 404, body = api_contract::ApiError)), operation_id = "post_api_v1_workspaces_workspace_id_invitations")]
pub(crate) async fn create_invitation(
    Path(workspace): Path<i64>,
    State(state): State<Arc<AuthState>>,
    Extension(user): Extension<User>,
    Json(body): Json<CreateInvitation>,
) -> Result<Json<InvitationEntity>, ApiError> {
    let id = usecases::create_invitation(state.repo.as_ref(), workspace, &user.id, body.email)
        .await
        .map_err(super::members::map_sharing_error)?;
    Ok(Json(InvitationEntity { id }))
}

#[utoipa::path(get, path = "/api/v1/auth/invitations", responses((status = 200, body = [Invitation]), (status = 401, body = api_contract::ApiError)), operation_id = "get_api_v1_auth_invitations")]
pub(crate) async fn inbox(
    State(state): State<Arc<AuthState>>,
    Extension(user): Extension<User>,
) -> Result<Json<Vec<Invitation>>, ApiError> {
    let items = usecases::invitations(state.repo.as_ref(), &user.id)
        .await
        .map_err(super::members::map_sharing_error)?;
    Ok(Json(items.into_iter().map(Into::into).collect()))
}

#[utoipa::path(post, path = "/api/v1/auth/invitations/{id}/accept", params(("id" = String, Path)), responses((status = 204), (status = 404, body = api_contract::ApiError)), operation_id = "post_api_v1_auth_invitations_id_accept")]
pub(crate) async fn accept_invitation(
    Path(id): Path<String>,
    State(state): State<Arc<AuthState>>,
    Extension(user): Extension<User>,
) -> Result<StatusCode, ApiError> {
    usecases::respond_invitation(state.repo.as_ref(), &id, &user.id, true)
        .await
        .map_err(super::members::map_sharing_error)?;
    Ok(StatusCode::NO_CONTENT)
}

#[utoipa::path(post, path = "/api/v1/auth/invitations/{id}/decline", params(("id" = String, Path)), responses((status = 204), (status = 404, body = api_contract::ApiError)), operation_id = "post_api_v1_auth_invitations_id_decline")]
pub(crate) async fn decline_invitation(
    Path(id): Path<String>,
    State(state): State<Arc<AuthState>>,
    Extension(user): Extension<User>,
) -> Result<StatusCode, ApiError> {
    usecases::respond_invitation(state.repo.as_ref(), &id, &user.id, false)
        .await
        .map_err(super::members::map_sharing_error)?;
    Ok(StatusCode::NO_CONTENT)
}
