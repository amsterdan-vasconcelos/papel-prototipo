use super::valid_name;
use crate::features::{
    table::app::error::{ApplicationError, Result},
    workspace::app::interfaces::WorkspaceRepository,
};
use api_contract::slugify;

async fn ensure_name(
    r: &dyn WorkspaceRepository,
    workspace: i64,
    name: &str,
    except: Option<(&str, i64)>,
) -> Result<()> {
    let available = r
        .entry_slug_available(workspace, &slugify(name), except)
        .await
        .map_err(ApplicationError::Internal)?;
    if available {
        Ok(())
    } else {
        Err(ApplicationError::Conflict(
            "já existe um item com esse nome neste workspace".to_owned(),
        ))
    }
}

pub async fn create_folder(
    r: &dyn WorkspaceRepository,
    id: i64,
    n: String,
    p: Option<i64>,
) -> Result<i64> {
    let name = valid_name(n)?;
    ensure_name(r, id, &name, None).await?;
    r.create_folder(id, &name, p)
        .await
        .map_err(ApplicationError::Internal)
}
pub async fn create_table(
    r: &dyn WorkspaceRepository,
    id: i64,
    n: String,
    f: Option<i64>,
) -> Result<i64> {
    let name = valid_name(n)?;
    ensure_name(r, id, &name, None).await?;
    r.create_table(id, &name, f)
        .await
        .map_err(ApplicationError::Internal)
}
pub async fn rename_folder(r: &dyn WorkspaceRepository, id: i64, n: String) -> Result<()> {
    let name = valid_name(n)?;
    let workspace = r
        .entry_workspace_id("folder", id)
        .await
        .map_err(ApplicationError::Internal)?;
    ensure_name(r, workspace, &name, Some(("folder", id))).await?;
    r.rename_folder(id, &name)
        .await
        .map_err(ApplicationError::Internal)
}
pub async fn delete_folder(r: &dyn WorkspaceRepository, id: i64) -> Result<()> {
    r.delete_folder(id)
        .await
        .map_err(ApplicationError::Internal)
}
pub async fn move_folder(r: &dyn WorkspaceRepository, id: i64, p: Option<i64>) -> Result<()> {
    r.move_folder(id, p)
        .await
        .map_err(ApplicationError::Internal)
}
pub async fn rename_table(r: &dyn WorkspaceRepository, id: i64, n: String) -> Result<()> {
    let name = valid_name(n)?;
    let workspace = r
        .entry_workspace_id("table", id)
        .await
        .map_err(ApplicationError::Internal)?;
    ensure_name(r, workspace, &name, Some(("table", id))).await?;
    r.rename_table(id, &name)
        .await
        .map_err(ApplicationError::Internal)
}
pub async fn delete_table(r: &dyn WorkspaceRepository, id: i64) -> Result<()> {
    r.delete_table(id).await.map_err(ApplicationError::Internal)
}
pub async fn move_table(r: &dyn WorkspaceRepository, id: i64, f: Option<i64>) -> Result<()> {
    r.move_table(id, f)
        .await
        .map_err(ApplicationError::Internal)
}
