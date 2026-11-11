use super::super::super::AuthState;
use crate::{error::ApiError, features::auth::app::usecases};
use api_contract::{UpdateMemberRole, WorkspaceMember};
use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
};
use std::sync::Arc;

#[utoipa::path(get, path = "/api/v1/workspaces/{workspace_id}/members", params(("workspace_id" = i64, Path)), responses((status = 200, body = [WorkspaceMember]), (status = 404, body = api_contract::ApiError)), operation_id = "get_api_v1_workspaces_workspace_id_members")]
pub(crate) async fn list_members(
    Path(workspace): Path<i64>,
    State(state): State<Arc<AuthState>>,
) -> Result<Json<Vec<WorkspaceMember>>, ApiError> {
    let items = usecases::members(state.repo.as_ref(), workspace)
        .await
        .map_err(map_sharing_error)?;
    Ok(Json(items.into_iter().map(Into::into).collect()))
}

#[utoipa::path(put, path = "/api/v1/workspaces/{workspace_id}/members/{user_id}", params(("workspace_id" = i64, Path), ("user_id" = String, Path)), request_body = UpdateMemberRole, responses((status = 204), (status = 400, body = api_contract::ApiError)), operation_id = "put_api_v1_workspaces_workspace_id_members_user_id")]
pub(crate) async fn update_member(
    Path((workspace, user)): Path<(i64, String)>,
    State(state): State<Arc<AuthState>>,
    Json(body): Json<UpdateMemberRole>,
) -> Result<StatusCode, ApiError> {
    usecases::change_role(state.repo.as_ref(), workspace, &user, &body.role)
        .await
        .map_err(map_sharing_error)?;
    Ok(StatusCode::NO_CONTENT)
}

#[utoipa::path(delete, path = "/api/v1/workspaces/{workspace_id}/members/{user_id}", params(("workspace_id" = i64, Path), ("user_id" = String, Path)), responses((status = 204), (status = 404, body = api_contract::ApiError)), operation_id = "delete_api_v1_workspaces_workspace_id_members_user_id")]
pub(crate) async fn remove_member(
    Path((workspace, user)): Path<(i64, String)>,
    State(state): State<Arc<AuthState>>,
) -> Result<StatusCode, ApiError> {
    usecases::remove_member(state.repo.as_ref(), workspace, &user)
        .await
        .map_err(map_sharing_error)?;
    Ok(StatusCode::NO_CONTENT)
}

pub(crate) fn map_sharing_error(error: anyhow::Error) -> ApiError {
    let message = error.to_string();
    if message.contains("não encontrado") {
        ApiError::NotFound(message)
    } else if message.contains("já existe") || message.contains("já é membro") {
        ApiError::Conflict(message)
    } else if message.contains("papel")
        || message.contains("si mesmo")
        || message.contains("selecione outro membro")
    {
        ApiError::Validation(message)
    } else {
        ApiError::Internal(error)
    }
}
