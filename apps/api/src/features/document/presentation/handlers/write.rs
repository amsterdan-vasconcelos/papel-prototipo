use crate::{
    error::ApiError,
    features::document::app::{interfaces::DocumentRepository, usecases},
};
use api_contract::{CreateDocument, CreatedEntity, EntityId, MoveDocument, UpdateDocument};
use axum::{
    Json,
    extract::{Path, State},
};
use std::sync::Arc;

type JsonResult<T> = Result<Json<T>, ApiError>;

#[utoipa::path(post, path = "/api/v1/workspaces/{workspace_id}/documents", params(("workspace_id" = i64, Path)), request_body = CreateDocument, responses((status = 200, body = CreatedEntity), (status = 400, body = api_contract::ApiError)), operation_id = "post_api_v1_workspaces_workspace_id_documents")]
pub(crate) async fn create(
    Path(workspace): Path<i64>,
    State(repo): State<Arc<dyn DocumentRepository>>,
    Json(body): Json<CreateDocument>,
) -> JsonResult<CreatedEntity> {
    let id = usecases::create(repo.as_ref(), workspace, body.name, body.folder_id).await?;
    Ok(Json(CreatedEntity { id }))
}

#[utoipa::path(put, path = "/api/v1/documents/{id}", params(("id" = i64, Path)), request_body = UpdateDocument, responses((status = 200, body = EntityId), (status = 400, body = api_contract::ApiError)), operation_id = "put_api_v1_documents_id")]
pub(crate) async fn update(
    Path(id): Path<i64>,
    State(repo): State<Arc<dyn DocumentRepository>>,
    Json(body): Json<UpdateDocument>,
) -> JsonResult<EntityId> {
    usecases::update(repo.as_ref(), id, body.name, body.content).await?;
    Ok(Json(EntityId { id }))
}

#[utoipa::path(put, path = "/api/v1/documents/{id}/move", params(("id" = i64, Path)), request_body = MoveDocument, responses((status = 200, body = EntityId), (status = 400, body = api_contract::ApiError)), operation_id = "put_api_v1_documents_id_move")]
pub(crate) async fn move_to(
    Path(id): Path<i64>,
    State(repo): State<Arc<dyn DocumentRepository>>,
    Json(body): Json<MoveDocument>,
) -> JsonResult<EntityId> {
    usecases::move_to(repo.as_ref(), id, body.folder_id).await?;
    Ok(Json(EntityId { id }))
}
