pub(crate) mod catalog;
pub(crate) mod entries;
mod mappers;

use crate::features::workspace::app::interfaces::WorkspaceRepository;
use axum::{
    Router,
    routing::{get, post, put},
};
use std::sync::Arc;

#[derive(utoipa::OpenApi)]
#[openapi(
    paths(
        catalog::read::list,
        catalog::write::create,
        catalog::read::overview,
        catalog::write::rename,
        catalog::write::delete,
        entries::folders::create_folder,
        entries::folders::rename_folder,
        entries::folders::delete_folder,
        entries::folders::move_folder,
        entries::tables::create_table,
        entries::tables::rename_table,
        entries::tables::delete_table,
        entries::tables::move_table
    ),
    components(schemas(api_contract::ApiError))
)]
pub(crate) struct OpenApiDoc;

pub fn router(repo: Arc<dyn WorkspaceRepository>) -> Router {
    Router::new()
        .route(
            "/api/v1/workspaces",
            get(catalog::list).post(catalog::create),
        )
        .route(
            "/api/v1/workspaces/{workspace_id}",
            get(catalog::overview)
                .put(catalog::rename)
                .delete(catalog::delete),
        )
        .route(
            "/api/v1/workspaces/{workspace_id}/folders",
            post(entries::create_folder),
        )
        .route(
            "/api/v1/folders/{id}",
            put(entries::rename_folder).delete(entries::delete_folder),
        )
        .route("/api/v1/folders/{id}/move", put(entries::move_folder))
        .route(
            "/api/v1/workspaces/{workspace_id}/tables",
            post(entries::create_table),
        )
        .route(
            "/api/v1/tables/{id}/meta",
            put(entries::rename_table).delete(entries::delete_table),
        )
        .route("/api/v1/tables/{id}/move", put(entries::move_table))
        .with_state(repo)
}
