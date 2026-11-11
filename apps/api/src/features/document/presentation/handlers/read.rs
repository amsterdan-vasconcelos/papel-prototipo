use crate::{
    error::ApiError,
    features::document::{
        app::{interfaces::DocumentRepository, usecases},
        domain::Document,
    },
};
use api_contract::{Document as DocumentDto, EntityId};
use axum::{
    Json,
    extract::{Path, State},
};
use std::sync::Arc;

type JsonResult<T> = Result<Json<T>, ApiError>;

#[utoipa::path(get, path = "/api/v1/documents/{id}", params(("id" = i64, Path)), responses((status = 200, body = DocumentDto), (status = 404, body = api_contract::ApiError)), operation_id = "get_api_v1_documents_id")]
pub(crate) async fn get(
    Path(id): Path<i64>,
    State(repo): State<Arc<dyn DocumentRepository>>,
) -> JsonResult<DocumentDto> {
    let document: Document = usecases::get(repo.as_ref(), id).await?;
    Ok(Json(document.into()))
}

#[utoipa::path(delete, path = "/api/v1/documents/{id}", params(("id" = i64, Path)), responses((status = 200, body = EntityId), (status = 404, body = api_contract::ApiError)), operation_id = "delete_api_v1_documents_id")]
pub(crate) async fn delete(
    Path(id): Path<i64>,
    State(repo): State<Arc<dyn DocumentRepository>>,
) -> JsonResult<EntityId> {
    usecases::delete(repo.as_ref(), id).await?;
    Ok(Json(EntityId { id }))
}
