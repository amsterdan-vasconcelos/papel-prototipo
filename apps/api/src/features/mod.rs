pub mod auth;
pub mod document;
pub mod editing;
pub mod table;
pub mod workspace;

use axum::{Router, middleware};
use std::sync::Arc;

use crate::features::{
    auth::presentation::{self as auth_presentation, AuthState},
    document::{app::interfaces::DocumentRepository, presentation as document_presentation},
    table::{app::interfaces::TableRepository, presentation as table_presentation},
    workspace::{app::interfaces::WorkspaceRepository, presentation as workspace_presentation},
};

pub fn router(
    repository: Arc<dyn TableRepository>,
    workspaces: Arc<dyn WorkspaceRepository>,
    documents: Arc<dyn DocumentRepository>,
    auth: AuthState,
) -> Router {
    Router::new()
        .merge(table_presentation::router(repository))
        .merge(workspace_presentation::router(workspaces))
        .merge(document_presentation::router(documents))
        .merge(auth_presentation::router(auth.clone()))
        .layer(middleware::from_fn_with_state(
            Arc::new(auth),
            auth_presentation::guard::authorize,
        ))
}
