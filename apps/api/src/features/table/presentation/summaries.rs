use crate::{
    error::ApiError,
    features::table::{
        app::{
            interfaces::TableRepository,
            usecases::{create_summary, delete_summary},
        },
        domain::SummaryDefinition,
    },
};
use api_contract::{CreatedEntity, EntityId, InsertSummary};
use axum::{
    Json,
    extract::{Path, State},
};
use std::sync::Arc;

use super::{ApiResult, dto::transfer};

#[utoipa::path(post, path = "/api/v1/tables/{table_id}/summaries", params(("table_id" = i64, Path)), request_body = InsertSummary, responses((status = 200, body = CreatedEntity), (status = 400, body = api_contract::ApiError)), operation_id = "post_api_v1_tables_table_id_summaries")]
pub(crate) async fn insert(
    Path(table_id): Path<i64>,
    State(repository): State<Arc<dyn TableRepository>>,
    Json(input): Json<InsertSummary>,
) -> ApiResult<CreatedEntity> {
    let summary = SummaryDefinition {
        id: 0,
        title: input.title,
        source: transfer(input.source)?,
    };
    let id = create_summary(repository.as_ref(), table_id, summary)
        .await
        .map_err(ApiError::from)?;
    Ok(Json(CreatedEntity { id }))
}

#[utoipa::path(delete, path = "/api/v1/tables/{table_id}/summaries/{id}", params(("table_id" = i64, Path), ("id" = i64, Path)), responses((status = 200, body = EntityId), (status = 400, body = api_contract::ApiError)), operation_id = "delete_api_v1_tables_table_id_summaries_id")]
pub(crate) async fn delete(
    State(repository): State<Arc<dyn TableRepository>>,
    Path((table_id, id)): Path<(i64, i64)>,
) -> ApiResult<EntityId> {
    delete_summary(repository.as_ref(), table_id, id)
        .await
        .map_err(ApiError::from)?;
    Ok(Json(EntityId { id }))
}
