use super::{TursoTableRepository, ensure_folder, helpers::workspace_id};
use anyhow::Result;

pub async fn move_to(repo: &TursoTableRepository, id: i64, folder: Option<i64>) -> Result<()> {
    let c = repo.database.connect()?;
    let workspace = workspace_id(&c, id).await?;
    if let Some(folder) = folder {
        ensure_folder(&c, workspace, folder).await?;
    }
    c.execute(
        "UPDATE workspace_documents SET folder_id=?1 WHERE id=?2",
        (folder, id),
    )
    .await?;
    Ok(())
}
