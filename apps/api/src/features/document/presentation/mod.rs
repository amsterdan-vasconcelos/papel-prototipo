pub(crate) mod handlers;
mod mappers;

use crate::features::document::app::interfaces::DocumentRepository;
use axum::{
    Router,
    routing::{get, post, put},
};
use std::sync::Arc;

#[derive(utoipa::OpenApi)]
#[openapi(
    paths(
        handlers::write::create,
        handlers::read::get,
        handlers::write::update,
        handlers::read::delete,
        handlers::write::move_to
    ),
    components(schemas(api_contract::ApiError))
)]
pub(crate) struct OpenApiDoc;

pub fn router(repo: Arc<dyn DocumentRepository>) -> Router {
    Router::new()
        .route(
            "/api/v1/workspaces/{workspace_id}/documents",
            post(handlers::create),
        )
        .route(
            "/api/v1/documents/{id}",
            get(handlers::get)
                .put(handlers::update)
                .delete(handlers::delete),
        )
        .route("/api/v1/documents/{id}/move", put(handlers::move_to))
        .with_state(repo)
}
