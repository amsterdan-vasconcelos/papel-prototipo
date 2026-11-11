use super::{TursoTableRepository, helpers::workspace_id};
use anyhow::Result;

pub async fn delete(repo: &TursoTableRepository, id: i64) -> Result<()> {
    let c = repo.database.connect()?;
    workspace_id(&c, id).await?;
    c.execute("DELETE FROM workspace_documents WHERE id=?1", (id,))
        .await?;
    Ok(())
}
