pub(crate) mod columns;
mod dto;
pub(crate) mod rows;
pub(crate) mod summaries;
pub(crate) mod table;
mod table_query;

use crate::{error::ApiError, features::table::app::interfaces::TableRepository};
use axum::{
    Router,
    routing::{get, post, put},
};
use std::sync::Arc;

#[derive(utoipa::OpenApi)]
#[openapi(
    paths(
        table::get_table,
        table::update_cell,
        columns::insert,
        columns::update,
        columns::delete,
        rows::insert,
        rows::delete,
        summaries::insert,
        summaries::delete
    ),
    components(schemas(api_contract::ApiError))
)]
pub(crate) struct OpenApiDoc;

type ApiResult<T> = Result<axum::Json<T>, ApiError>;

pub fn router(repository: Arc<dyn TableRepository>) -> Router {
    Router::new()
        .route("/api/v1/tables/{table_id}", get(table::get_table))
        .route("/api/v1/tables/{table_id}/cells", put(table::update_cell))
        .route(
            "/api/v1/tables/{table_id}/columns",
            post(columns::insert).put(columns::update),
        )
        .route(
            "/api/v1/tables/{table_id}/columns/{id}",
            axum::routing::delete(columns::delete),
        )
        .route("/api/v1/tables/{table_id}/rows", post(rows::insert))
        .route(
            "/api/v1/tables/{table_id}/rows/{id}",
            axum::routing::delete(rows::delete),
        )
        .route(
            "/api/v1/tables/{table_id}/summaries",
            post(summaries::insert),
        )
        .route(
            "/api/v1/tables/{table_id}/summaries/{id}",
            axum::routing::delete(summaries::delete),
        )
        .with_state(repository)
}
