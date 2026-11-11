use crate::{
    error::ApiError,
    features::table::app::{
        interfaces::TableRepository,
        usecases::{create_column, delete_column, update_column},
    },
};
use api_contract::{CreatedEntity, InsertColumn, UpdateColumn};
use axum::{
    Json,
    extract::{Path, State},
};
use std::sync::Arc;

use super::{ApiResult, dto::transfer};

#[utoipa::path(post, path = "/api/v1/tables/{table_id}/columns", params(("table_id" = i64, Path)), request_body = InsertColumn, responses((status = 200, body = CreatedEntity), (status = 400, body = api_contract::ApiError)), operation_id = "post_api_v1_tables_table_id_columns")]
pub(crate) async fn insert(
    Path(table_id): Path<i64>,
    State(repository): State<Arc<dyn TableRepository>>,
    Json(input): Json<InsertColumn>,
) -> ApiResult<CreatedEntity> {
    let kind = transfer(input.kind)?;
    let id = create_column(
        repository.as_ref(),
        table_id,
        input.position,
        input.name,
        kind,
    )
    .await
    .map_err(ApiError::from)?;
    Ok(Json(CreatedEntity { id }))
}

#[utoipa::path(put, path = "/api/v1/tables/{table_id}/columns", params(("table_id" = i64, Path)), request_body = UpdateColumn, responses((status = 200, body = CreatedEntity), (status = 400, body = api_contract::ApiError)), operation_id = "put_api_v1_tables_table_id_columns")]
pub(crate) async fn update(
    Path(table_id): Path<i64>,
    State(repository): State<Arc<dyn TableRepository>>,
    Json(input): Json<UpdateColumn>,
) -> ApiResult<CreatedEntity> {
    let kind = transfer(input.kind)?;
    update_column(repository.as_ref(), table_id, input.id, input.name, kind)
        .await
        .map_err(ApiError::from)?;
    Ok(Json(CreatedEntity { id: input.id }))
}

#[utoipa::path(delete, path = "/api/v1/tables/{table_id}/columns/{id}", params(("table_id" = i64, Path), ("id" = i64, Path)), responses((status = 200, body = CreatedEntity), (status = 400, body = api_contract::ApiError)), operation_id = "delete_api_v1_tables_table_id_columns_id")]
pub(crate) async fn delete(
    State(repository): State<Arc<dyn TableRepository>>,
    Path((table_id, id)): Path<(i64, i64)>,
) -> ApiResult<CreatedEntity> {
    delete_column(repository.as_ref(), table_id, id)
        .await
        .map_err(ApiError::from)?;
    Ok(Json(CreatedEntity { id }))
}
