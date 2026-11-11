use crate::{
    error::ApiError,
    features::{
        auth::domain::User as AuthUser,
        workspace::app::{interfaces::WorkspaceRepository, usecases},
    },
};
use api_contract::{CreateWorkspace, CreatedEntity, RenameEntry};
use axum::{
    Extension, Json,
    extract::{Path, State},
};
use std::sync::Arc;

type ResultJson<T> = Result<Json<T>, ApiError>;

#[utoipa::path(post, path = "/api/v1/workspaces", request_body = CreateWorkspace, responses((status = 200, body = CreatedEntity), (status = 400, body = api_contract::ApiError)), operation_id = "post_api_v1_workspaces")]
pub(crate) async fn create(
    State(repo): State<Arc<dyn WorkspaceRepository>>,
    Extension(user): Extension<AuthUser>,
    Json(body): Json<CreateWorkspace>,
) -> ResultJson<CreatedEntity> {
    let id = usecases::create_workspace(repo.as_ref(), &user.id, body.name).await?;
    Ok(Json(CreatedEntity { id }))
}

#[utoipa::path(put, path = "/api/v1/workspaces/{workspace_id}", params(("workspace_id" = i64, Path)), request_body = RenameEntry, responses((status = 200, body = CreatedEntity), (status = 400, body = api_contract::ApiError)), operation_id = "put_api_v1_workspaces_workspace_id")]
pub(crate) async fn rename(
    Path(id): Path<i64>,
    State(repo): State<Arc<dyn WorkspaceRepository>>,
    Extension(user): Extension<AuthUser>,
    Json(body): Json<RenameEntry>,
) -> ResultJson<CreatedEntity> {
    usecases::rename_workspace(repo.as_ref(), &user.id, id, body.name).await?;
    Ok(Json(CreatedEntity { id }))
}

#[utoipa::path(delete, path = "/api/v1/workspaces/{workspace_id}", params(("workspace_id" = i64, Path)), responses((status = 200, body = CreatedEntity), (status = 404, body = api_contract::ApiError)), operation_id = "delete_api_v1_workspaces_workspace_id")]
pub(crate) async fn delete(
    Path(id): Path<i64>,
    State(repo): State<Arc<dyn WorkspaceRepository>>,
) -> ResultJson<CreatedEntity> {
    usecases::delete_workspace(repo.as_ref(), id).await?;
    Ok(Json(CreatedEntity { id }))
}
