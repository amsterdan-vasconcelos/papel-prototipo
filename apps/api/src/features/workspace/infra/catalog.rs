mod overview;
use crate::features::table::infra::TursoTableRepository;
use crate::features::workspace::domain::Workspace;
use anyhow::Result;

pub(super) use overview::overview;

pub(super) async fn workspaces(repo: &TursoTableRepository, user: &str) -> Result<Vec<Workspace>> {
    let mut rows = repo
        .database
        .connect()?
        .query("SELECT w.id,w.name,(SELECT user_id FROM workspace_members WHERE workspace_id=w.id AND role='owner') FROM workspaces w JOIN workspace_members m ON m.workspace_id=w.id WHERE m.user_id=?1 ORDER BY w.id", (user,))
        .await?;
    let mut list = Vec::new();
    while let Some(row) = rows.next().await? {
        list.push(Workspace {
            id: row.get(0)?,
            name: row.get(1)?,
            owner_id: row.get(2)?,
        });
    }
    Ok(list)
}
pub(super) async fn create(repo: &TursoTableRepository, user: &str, name: &str) -> Result<i64> {
    let c = repo.database.connect()?;
    c.execute("INSERT INTO workspaces(name) VALUES(?1)", (name,))
        .await?;
    let id = c.last_insert_rowid();
    c.execute("INSERT INTO workspace_members(workspace_id,user_id,role,joined_at) VALUES(?1,?2,'owner',unixepoch())", (id,user)).await?;
    Ok(id)
}
pub(super) async fn rename(
    repo: &TursoTableRepository,
    _user: &str,
    id: i64,
    name: &str,
) -> Result<()> {
    repo.database
        .connect()?
        .execute("UPDATE workspaces SET name=?1 WHERE id=?2", (name, id))
        .await?;
    Ok(())
}
pub(super) async fn delete(repo: &TursoTableRepository, id: i64) -> Result<()> {
    let c = repo.database.connect()?;
    let mut count = c.query("SELECT COUNT(*) FROM workspaces", ()).await?;
    anyhow::ensure!(
        count.next().await?.unwrap().get::<i64>(0)? > 1,
        "o último workspace não pode ser removido"
    );
    let mut rows = c
        .query(
            "SELECT id FROM workspace_tables WHERE workspace_id=?1",
            (id,),
        )
        .await?;
    let mut ids = Vec::new();
    while let Some(row) = rows.next().await? {
        ids.push(row.get::<i64>(0)?);
    }
    drop(rows);
    for table in ids {
        super::entries::tables::delete(repo, table).await?;
    }
    c.execute(
        "DELETE FROM workspace_documents WHERE workspace_id=?1",
        (id,),
    )
    .await?;
    c.execute(
        "DELETE FROM workspace_invitations WHERE workspace_id=?1",
        (id,),
    )
    .await?;
    c.execute("DELETE FROM workspace_members WHERE workspace_id=?1", (id,))
        .await?;
    c.execute("DELETE FROM workspace_folders WHERE workspace_id=?1", (id,))
        .await?;
    c.execute("DELETE FROM workspaces WHERE id=?1", (id,))
        .await?;
    Ok(())
}
