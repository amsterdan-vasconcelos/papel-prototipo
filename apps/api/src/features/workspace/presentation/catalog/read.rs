use crate::{
    error::ApiError,
    features::{
        auth::domain::User as AuthUser,
        workspace::app::{interfaces::WorkspaceRepository, usecases},
    },
};
use api_contract::{Workspace, WorkspaceOverview};
use axum::{
    Extension, Json,
    extract::{Path, State},
};
use std::sync::Arc;

type ResultJson<T> = Result<Json<T>, ApiError>;

#[utoipa::path(get, path = "/api/v1/workspaces", responses((status = 200, body = [Workspace]), (status = 401, body = api_contract::ApiError)), operation_id = "get_api_v1_workspaces")]
pub(crate) async fn list(
    State(repo): State<Arc<dyn WorkspaceRepository>>,
    Extension(user): Extension<AuthUser>,
) -> ResultJson<Vec<Workspace>> {
    let items = usecases::workspaces(repo.as_ref(), &user.id).await?;
    Ok(Json(items.into_iter().map(Into::into).collect()))
}

#[utoipa::path(get, path = "/api/v1/workspaces/{workspace_id}", params(("workspace_id" = i64, Path)), responses((status = 200, body = WorkspaceOverview), (status = 404, body = api_contract::ApiError)), operation_id = "get_api_v1_workspaces_workspace_id")]
pub(crate) async fn overview(
    Path(id): Path<i64>,
    State(repo): State<Arc<dyn WorkspaceRepository>>,
) -> ResultJson<WorkspaceOverview> {
    Ok(Json(usecases::overview(repo.as_ref(), id).await?.into()))
}
