use crate::{
    error::ApiError,
    features::table::app::{
        interfaces::TableRepository,
        usecases::{create_row, delete_row},
    },
};
use api_contract::{CreatedEntity, InsertRow};
use axum::{
    Json,
    extract::{Path, State},
};
use std::sync::Arc;

use super::ApiResult;

#[utoipa::path(post, path = "/api/v1/tables/{table_id}/rows", params(("table_id" = i64, Path)), request_body = InsertRow, responses((status = 200, body = CreatedEntity), (status = 400, body = api_contract::ApiError)), operation_id = "post_api_v1_tables_table_id_rows")]
pub(crate) async fn insert(
    Path(table_id): Path<i64>,
    State(repository): State<Arc<dyn TableRepository>>,
    Json(input): Json<InsertRow>,
) -> ApiResult<CreatedEntity> {
    let id = create_row(repository.as_ref(), table_id, input.position)
        .await
        .map_err(ApiError::from)?;
    Ok(Json(CreatedEntity { id }))
}

#[utoipa::path(delete, path = "/api/v1/tables/{table_id}/rows/{id}", params(("table_id" = i64, Path), ("id" = i64, Path)), responses((status = 200, body = CreatedEntity), (status = 400, body = api_contract::ApiError)), operation_id = "delete_api_v1_tables_table_id_rows_id")]
pub(crate) async fn delete(
    State(repository): State<Arc<dyn TableRepository>>,
    Path((table_id, id)): Path<(i64, i64)>,
) -> ApiResult<CreatedEntity> {
    delete_row(repository.as_ref(), table_id, id)
        .await
        .map_err(ApiError::from)?;
    Ok(Json(CreatedEntity { id }))
}
