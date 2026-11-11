use super::{TursoTableRepository, helpers::workspace_id};
use anyhow::Result;

pub async fn update(repo: &TursoTableRepository, id: i64, name: &str, content: &str) -> Result<()> {
    let c = repo.database.connect()?;
    workspace_id(&c, id).await?;
    c.execute(
        "UPDATE workspace_documents SET name=?1,content=?2 WHERE id=?3",
        (name, content, id),
    )
    .await?;
    Ok(())
}
