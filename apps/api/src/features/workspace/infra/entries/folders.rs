use super::helpers::{ensure_parent, ensure_workspace, workspace_id};
use crate::features::table::infra::TursoTableRepository;
use anyhow::{Result, ensure};

pub(crate) async fn create(
    repo: &TursoTableRepository,
    workspace: i64,
    name: &str,
    parent: Option<i64>,
) -> Result<i64> {
    let c = repo.database.connect()?;
    ensure_workspace(&c, workspace).await?;
    if let Some(parent) = parent {
        ensure_parent(&c, workspace, parent).await?;
    }
    c.execute("INSERT INTO workspace_folders (workspace_id,parent_id,name,position) VALUES (?1,?2,?3,(SELECT COUNT(*) FROM workspace_folders WHERE workspace_id=?1 AND parent_id IS ?2))", (workspace,parent,name)).await?;
    Ok(c.last_insert_rowid())
}

pub(crate) async fn rename(repo: &TursoTableRepository, id: i64, name: &str) -> Result<()> {
    repo.database
        .connect()?
        .execute(
            "UPDATE workspace_folders SET name=?1 WHERE id=?2",
            (name, id),
        )
        .await?;
    Ok(())
}

pub(crate) async fn delete(repo: &TursoTableRepository, id: i64) -> Result<()> {
    let c = repo.database.connect()?;
    let mut rows = c.query("SELECT (SELECT COUNT(*) FROM workspace_folders WHERE parent_id=?1)+(SELECT COUNT(*) FROM workspace_tables WHERE folder_id=?1)+(SELECT COUNT(*) FROM workspace_documents WHERE folder_id=?1)", (id,)).await?;
    let count = rows
        .next()
        .await?
        .ok_or_else(|| anyhow::anyhow!("pasta não encontrada"))?
        .get::<i64>(0)?;
    ensure!(
        count == 0,
        "mova ou exclua os itens da pasta antes de removê-la"
    );
    c.execute("DELETE FROM workspace_folders WHERE id=?1", (id,))
        .await?;
    Ok(())
}

pub(crate) async fn move_to(
    repo: &TursoTableRepository,
    id: i64,
    parent: Option<i64>,
) -> Result<()> {
    let c = repo.database.connect()?;
    let workspace = workspace_id(&c, id).await?;
    if let Some(parent) = parent {
        ensure_parent(&c, workspace, parent).await?;
        let mut rows = c.query("WITH RECURSIVE descendants(id) AS (SELECT ?1 UNION ALL SELECT f.id FROM workspace_folders f JOIN descendants d ON f.parent_id=d.id) SELECT COUNT(*) FROM descendants WHERE id=?2", (id,parent)).await?;
        ensure!(
            rows.next().await?.unwrap().get::<i64>(0)? == 0,
            "uma pasta não pode ser movida para si mesma ou para uma subpasta"
        );
    }
    c.execute(
        "UPDATE workspace_folders SET parent_id=?1 WHERE id=?2",
        (parent, id),
    )
    .await?;
    Ok(())
}
