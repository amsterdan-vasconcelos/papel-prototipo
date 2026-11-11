use super::{TursoTableRepository, ensure_folder, helpers::ensure_workspace};
use anyhow::Result;

pub async fn create(
    repo: &TursoTableRepository,
    workspace: i64,
    name: &str,
    folder: Option<i64>,
) -> Result<i64> {
    let c = repo.database.connect()?;
    ensure_workspace(&c, workspace).await?;
    if let Some(folder) = folder {
        ensure_folder(&c, workspace, folder).await?;
    }
    c.execute(
        "INSERT INTO workspace_documents (workspace_id,folder_id,name,position) VALUES (?1,?2,?3,(SELECT COUNT(*) FROM workspace_documents WHERE workspace_id=?1 AND folder_id IS ?2))",
        (workspace, folder, name),
    ).await?;
    Ok(c.last_insert_rowid())
}
