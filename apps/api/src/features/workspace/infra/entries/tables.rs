use crate::features::table::infra::TursoTableRepository;
use anyhow::{Result, ensure};

pub(crate) async fn create(
    repo: &TursoTableRepository,
    workspace: i64,
    name: &str,
    folder: Option<i64>,
) -> Result<i64> {
    let c = repo.database.connect()?;
    let mut rows = c
        .query("SELECT COUNT(*) FROM workspaces WHERE id=?1", (workspace,))
        .await?;
    ensure!(
        rows.next().await?.unwrap().get::<i64>(0)? == 1,
        "workspace não encontrado"
    );
    if let Some(folder) = folder {
        ensure_folder(&c, workspace, folder).await?;
    }
    c.execute("INSERT INTO workspace_tables (workspace_id,folder_id,name,position) VALUES (?1,?2,?3,(SELECT COUNT(*) FROM workspace_tables WHERE workspace_id=?1 AND folder_id IS ?2))",(workspace,folder,name)).await?;
    Ok(c.last_insert_rowid())
}

pub(crate) async fn rename(repo: &TursoTableRepository, id: i64, name: &str) -> Result<()> {
    repo.database
        .connect()?
        .execute(
            "UPDATE workspace_tables SET name=?1 WHERE id=?2",
            (name, id),
        )
        .await?;
    Ok(())
}

pub(crate) async fn delete(repo: &TursoTableRepository, id: i64) -> Result<()> {
    let c = repo.database.connect()?;
    c.execute(
        "DELETE FROM ledger_cells WHERE row_id IN (SELECT id FROM ledger_rows WHERE table_id=?1)",
        (id,),
    )
    .await?;
    c.execute("DELETE FROM ledger_rows WHERE table_id=?1", (id,))
        .await?;
    c.execute("DELETE FROM ledger_columns WHERE table_id=?1", (id,))
        .await?;
    c.execute("DELETE FROM ledger_summaries WHERE table_id=?1", (id,))
        .await?;
    c.execute("DELETE FROM workspace_tables WHERE id=?1", (id,))
        .await?;
    Ok(())
}

pub(crate) async fn move_to(
    repo: &TursoTableRepository,
    id: i64,
    folder: Option<i64>,
) -> Result<()> {
    let c = repo.database.connect()?;
    let workspace = table_workspace(&c, id).await?;
    if let Some(folder) = folder {
        ensure_folder(&c, workspace, folder).await?;
    }
    c.execute(
        "UPDATE workspace_tables SET folder_id=?1 WHERE id=?2",
        (folder, id),
    )
    .await?;
    Ok(())
}

async fn table_workspace(c: &turso::Connection, id: i64) -> Result<i64> {
    let mut rows = c
        .query(
            "SELECT workspace_id FROM workspace_tables WHERE id=?1",
            (id,),
        )
        .await?;
    Ok(rows
        .next()
        .await?
        .ok_or_else(|| anyhow::anyhow!("tabela não encontrada"))?
        .get(0)?)
}
async fn ensure_folder(c: &turso::Connection, workspace: i64, id: i64) -> Result<()> {
    let mut rows = c
        .query(
            "SELECT COUNT(*) FROM workspace_folders WHERE workspace_id=?1 AND id=?2",
            (workspace, id),
        )
        .await?;
    ensure!(
        rows.next().await?.unwrap().get::<i64>(0)? == 1,
        "pasta não pertence ao workspace"
    );
    Ok(())
}
