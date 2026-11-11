use crate::{
    error::ApiError,
    features::workspace::app::{interfaces::WorkspaceRepository, usecases},
};
use api_contract::{CreateFolder, CreatedEntity, MoveFolder, RenameEntry};
use axum::{
    Json,
    extract::{Path, State},
};
use std::sync::Arc;

type ResultJson<T> = Result<Json<T>, ApiError>;

#[utoipa::path(post, path = "/api/v1/workspaces/{workspace_id}/folders", params(("workspace_id" = i64, Path)), request_body = CreateFolder, responses((status = 200, body = CreatedEntity), (status = 400, body = api_contract::ApiError)), operation_id = "post_api_v1_workspaces_workspace_id_folders")]
pub(crate) async fn create_folder(
    Path(workspace): Path<i64>,
    State(repo): State<Arc<dyn WorkspaceRepository>>,
    Json(body): Json<CreateFolder>,
) -> ResultJson<CreatedEntity> {
    let id = usecases::create_folder(repo.as_ref(), workspace, body.name, body.parent_id).await?;
    Ok(Json(CreatedEntity { id }))
}

#[utoipa::path(put, path = "/api/v1/folders/{id}", params(("id" = i64, Path)), request_body = RenameEntry, responses((status = 200, body = CreatedEntity), (status = 400, body = api_contract::ApiError)), operation_id = "put_api_v1_folders_id")]
pub(crate) async fn rename_folder(
    Path(id): Path<i64>,
    State(repo): State<Arc<dyn WorkspaceRepository>>,
    Json(body): Json<RenameEntry>,
) -> ResultJson<CreatedEntity> {
    usecases::rename_folder(repo.as_ref(), id, body.name).await?;
    Ok(Json(CreatedEntity { id }))
}

#[utoipa::path(delete, path = "/api/v1/folders/{id}", params(("id" = i64, Path)), responses((status = 200, body = CreatedEntity), (status = 404, body = api_contract::ApiError)), operation_id = "delete_api_v1_folders_id")]
pub(crate) async fn delete_folder(
    Path(id): Path<i64>,
    State(repo): State<Arc<dyn WorkspaceRepository>>,
) -> ResultJson<CreatedEntity> {
    usecases::delete_folder(repo.as_ref(), id).await?;
    Ok(Json(CreatedEntity { id }))
}

#[utoipa::path(put, path = "/api/v1/folders/{id}/move", params(("id" = i64, Path)), request_body = MoveFolder, responses((status = 200, body = CreatedEntity), (status = 400, body = api_contract::ApiError)), operation_id = "put_api_v1_folders_id_move")]
pub(crate) async fn move_folder(
    Path(id): Path<i64>,
    State(repo): State<Arc<dyn WorkspaceRepository>>,
    Json(body): Json<MoveFolder>,
) -> ResultJson<CreatedEntity> {
    usecases::move_folder(repo.as_ref(), id, body.parent_id).await?;
    Ok(Json(CreatedEntity { id }))
}
