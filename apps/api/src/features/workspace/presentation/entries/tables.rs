use crate::{
    error::ApiError,
    features::workspace::app::{interfaces::WorkspaceRepository, usecases},
};
use api_contract::{CreateTable, CreatedEntity, EntityId, MoveTable, RenameEntry};
use axum::{
    Json,
    extract::{Path, State},
};
use std::sync::Arc;

type ResultJson<T> = Result<Json<T>, ApiError>;

#[utoipa::path(post, path = "/api/v1/workspaces/{workspace_id}/tables", params(("workspace_id" = i64, Path)), request_body = CreateTable, responses((status = 200, body = CreatedEntity), (status = 400, body = api_contract::ApiError)), operation_id = "post_api_v1_workspaces_workspace_id_tables")]
pub(crate) async fn create_table(
    Path(workspace): Path<i64>,
    State(repo): State<Arc<dyn WorkspaceRepository>>,
    Json(body): Json<CreateTable>,
) -> ResultJson<CreatedEntity> {
    let id = usecases::create_table(repo.as_ref(), workspace, body.name, body.folder_id).await?;
    Ok(Json(CreatedEntity { id }))
}

#[utoipa::path(put, path = "/api/v1/tables/{id}/meta", params(("id" = i64, Path)), request_body = RenameEntry, responses((status = 200, body = CreatedEntity), (status = 400, body = api_contract::ApiError)), operation_id = "put_api_v1_tables_id_meta")]
pub(crate) async fn rename_table(
    Path(id): Path<i64>,
    State(repo): State<Arc<dyn WorkspaceRepository>>,
    Json(body): Json<RenameEntry>,
) -> ResultJson<CreatedEntity> {
    usecases::rename_table(repo.as_ref(), id, body.name).await?;
    Ok(Json(CreatedEntity { id }))
}

#[utoipa::path(delete, path = "/api/v1/tables/{id}/meta", params(("id" = i64, Path)), responses((status = 200, body = EntityId), (status = 404, body = api_contract::ApiError)), operation_id = "delete_api_v1_tables_id_meta")]
pub(crate) async fn delete_table(
    Path(id): Path<i64>,
    State(repo): State<Arc<dyn WorkspaceRepository>>,
) -> ResultJson<EntityId> {
    usecases::delete_table(repo.as_ref(), id).await?;
    Ok(Json(EntityId { id }))
}

#[utoipa::path(put, path = "/api/v1/tables/{id}/move", params(("id" = i64, Path)), request_body = MoveTable, responses((status = 200, body = CreatedEntity), (status = 400, body = api_contract::ApiError)), operation_id = "put_api_v1_tables_id_move")]
pub(crate) async fn move_table(
    Path(id): Path<i64>,
    State(repo): State<Arc<dyn WorkspaceRepository>>,
    Json(body): Json<MoveTable>,
) -> ResultJson<CreatedEntity> {
    usecases::move_table(repo.as_ref(), id, body.folder_id).await?;
    Ok(Json(CreatedEntity { id }))
}
