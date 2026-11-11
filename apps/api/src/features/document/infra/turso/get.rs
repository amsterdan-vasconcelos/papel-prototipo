use super::TursoTableRepository;
use crate::features::document::domain::Document;
use anyhow::{Result, anyhow};

pub async fn get(repo: &TursoTableRepository, id: i64) -> Result<Document> {
    let c = repo.database.connect()?;
    let mut rows = c.query(
        "SELECT id,workspace_id,folder_id,name,content,position FROM workspace_documents WHERE id=?1",
        (id,),
    ).await?;
    let row = rows
        .next()
        .await?
        .ok_or_else(|| anyhow!("documento não encontrado"))?;
    Ok(Document {
        id: row.get(0)?,
        workspace_id: row.get(1)?,
        folder_id: row.get(2)?,
        name: row.get(3)?,
        content: row.get(4)?,
        position: row.get(5)?,
    })
}
