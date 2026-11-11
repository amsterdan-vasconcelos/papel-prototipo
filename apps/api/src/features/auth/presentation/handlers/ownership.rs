use super::super::AuthState;
use super::sharing::map_sharing_error;
use crate::{
    error::ApiError,
    features::auth::{app::usecases, domain::User},
};
use api_contract::TransferOwnership;
use axum::{
    Extension, Json,
    extract::{Path, State},
    http::StatusCode,
};
use std::sync::Arc;

#[utoipa::path(post, path = "/api/v1/workspaces/{workspace_id}/transfer-ownership", params(("workspace_id" = i64, Path)), request_body = TransferOwnership, responses((status = 204), (status = 403, body = api_contract::ApiError)), operation_id = "post_api_v1_workspaces_workspace_id_transfer_ownership")]
pub(crate) async fn transfer_ownership(
    Path(workspace): Path<i64>,
    State(state): State<Arc<AuthState>>,
    Extension(owner): Extension<User>,
    Json(body): Json<TransferOwnership>,
) -> Result<StatusCode, ApiError> {
    usecases::transfer_ownership(state.repo.as_ref(), workspace, &owner.id, &body.user_id)
        .await
        .map_err(map_sharing_error)?;
    Ok(StatusCode::NO_CONTENT)
}
