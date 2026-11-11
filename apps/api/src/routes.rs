use axum::Router;
use std::sync::Arc;

use crate::features::{
    auth::presentation::AuthState, document::app::interfaces::DocumentRepository,
    table::app::interfaces::TableRepository, workspace::app::interfaces::WorkspaceRepository,
};

pub fn router(
    repository: Arc<dyn TableRepository>,
    workspaces: Arc<dyn WorkspaceRepository>,
    documents: Arc<dyn DocumentRepository>,
    auth: AuthState,
) -> Router {
    crate::features::router(repository, workspaces, documents, auth).route(
        "/api/v1/openapi.json",
        axum::routing::get(crate::openapi::serve),
    )
}
