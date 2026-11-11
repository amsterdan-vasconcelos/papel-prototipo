use crate::{
    error::ApiError,
    features::table::app::{
        interfaces::{TableRepository, TableViewRequest},
        usecases::{load_table, load_table_view, update_cell as update_cell_usecase},
    },
};
use api_contract::{Summary, TableSnapshot};
use axum::{
    Json,
    extract::{Path, RawQuery, State},
};
use std::sync::Arc;

use super::{ApiResult, dto::transfer, table_query::parse_view_query};
use api_contract::UpdateCell;
#[utoipa::path(get, path = "/api/v1/tables/{table_id}", params(("table_id" = i64, Path), ("sort" = Option<String>, Query), ("direction" = Option<String>, Query), ("filter" = Option<Vec<String>>, Query), ("option" = Option<Vec<String>>, Query)), responses((status = 200, body = TableSnapshot), (status = 400, body = api_contract::ApiError)), operation_id = "get_api_v1_tables_table_id")]
pub(crate) async fn get_table(
    Path(table_id): Path<i64>,
    State(repository): State<Arc<dyn TableRepository>>,
    RawQuery(raw_query): RawQuery,
) -> ApiResult<TableSnapshot> {
    let (sort_column_name, sort_direction, filters) =
        parse_view_query(raw_query.as_deref().unwrap_or_default())?;
    let request = TableViewRequest {
        sort_column_name,
        sort_direction,
        filters,
    };
    let snapshot = load_table_view(repository.as_ref(), table_id, request)
        .await
        .map_err(ApiError::from)?;
    Ok(Json(transfer(snapshot)?))
}

#[utoipa::path(put, path = "/api/v1/tables/{table_id}/cells", params(("table_id" = i64, Path)), request_body = UpdateCell, responses((status = 200, body = Summary), (status = 400, body = api_contract::ApiError)), operation_id = "put_api_v1_tables_table_id_cells")]
pub(crate) async fn update_cell(
    Path(table_id): Path<i64>,
    State(repository): State<Arc<dyn TableRepository>>,
    Json(input): Json<UpdateCell>,
) -> ApiResult<Summary> {
    update_cell_usecase(
        repository.as_ref(),
        table_id,
        input.row_id,
        input.column_id,
        input.value,
    )
    .await
    .map_err(ApiError::from)?;
    let snapshot = load_table(repository.as_ref(), table_id)
        .await
        .map_err(ApiError::from)?;
    Ok(Json(transfer(snapshot.summary)?))
}
