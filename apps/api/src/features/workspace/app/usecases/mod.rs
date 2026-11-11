use crate::features::table::app::error::{ApplicationError, Result};
use crate::features::workspace::{
    app::interfaces::WorkspaceRepository,
    domain::{Workspace, WorkspaceOverview},
};
mod entries;
mod validation;
pub use entries::{
    create_folder, create_table, delete_folder, delete_table, move_folder, move_table,
    rename_folder, rename_table,
};
use validation::valid_name;

pub async fn workspaces(repo: &dyn WorkspaceRepository, user_id: &str) -> Result<Vec<Workspace>> {
    repo.workspaces(user_id)
        .await
        .map_err(ApplicationError::Internal)
}

pub async fn create_workspace(
    repo: &dyn WorkspaceRepository,
    user_id: &str,
    name: String,
) -> Result<i64> {
    let name = valid_name(name)?;
    let slug = api_contract::slugify(&name);
    if !repo
        .workspace_slug_available(user_id, &slug, None)
        .await
        .map_err(ApplicationError::Internal)?
    {
        return Err(ApplicationError::Conflict(
            "já existe um workspace com esse nome".to_owned(),
        ));
    }
    repo.create_workspace(user_id, &name)
        .await
        .map_err(ApplicationError::Internal)
}
pub async fn rename_workspace(
    repo: &dyn WorkspaceRepository,
    user_id: &str,
    id: i64,
    name: String,
) -> Result<()> {
    let name = valid_name(name)?;
    let slug = api_contract::slugify(&name);
    if !repo
        .workspace_slug_available(user_id, &slug, Some(id))
        .await
        .map_err(ApplicationError::Internal)?
    {
        return Err(ApplicationError::Conflict(
            "já existe um workspace com esse nome".to_owned(),
        ));
    }
    repo.rename_workspace(user_id, id, &name)
        .await
        .map_err(ApplicationError::Internal)
}
pub async fn delete_workspace(repo: &dyn WorkspaceRepository, id: i64) -> Result<()> {
    repo.delete_workspace(id)
        .await
        .map_err(ApplicationError::Internal)
}

pub async fn overview(repo: &dyn WorkspaceRepository, id: i64) -> Result<WorkspaceOverview> {
    repo.overview(id).await.map_err(ApplicationError::Internal)
}
