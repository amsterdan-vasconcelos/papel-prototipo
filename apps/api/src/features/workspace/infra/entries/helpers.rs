use anyhow::{Result, ensure};

pub(super) async fn workspace_id(c: &turso::Connection, id: i64) -> Result<i64> {
    let mut rows = c
        .query(
            "SELECT workspace_id FROM workspace_folders WHERE id=?1",
            (id,),
        )
        .await?;
    Ok(rows
        .next()
        .await?
        .ok_or_else(|| anyhow::anyhow!("pasta não encontrada"))?
        .get(0)?)
}
pub(super) async fn ensure_workspace(c: &turso::Connection, id: i64) -> Result<()> {
    let mut rows = c
        .query("SELECT COUNT(*) FROM workspaces WHERE id=?1", (id,))
        .await?;
    ensure!(
        rows.next().await?.unwrap().get::<i64>(0)? == 1,
        "workspace não encontrado"
    );
    Ok(())
}
pub(super) async fn ensure_parent(
    c: &turso::Connection,
    workspace: i64,
    folder: i64,
) -> Result<()> {
    let mut rows = c
        .query(
            "SELECT COUNT(*) FROM workspace_folders WHERE id=?1 AND workspace_id=?2",
            (folder, workspace),
        )
        .await?;
    ensure!(
        rows.next().await?.unwrap().get::<i64>(0)? == 1,
        "pasta não pertence ao workspace"
    );
    Ok(())
}
