use crate::features::table::infra::TursoTableRepository;
use anyhow::Result;

pub async fn workspace_role(
    repo: &TursoTableRepository,
    user: &str,
    workspace: i64,
) -> Result<Option<String>> {
    let mut rows = repo
        .database
        .connect()?
        .query(
            "SELECT role FROM workspace_members WHERE user_id=?1 AND workspace_id=?2",
            (user, workspace),
        )
        .await?;
    Ok(rows.next().await?.map(|row| row.get(0)).transpose()?)
}
pub async fn resource_workspace(
    repo: &TursoTableRepository,
    kind: &str,
    id: i64,
) -> Result<Option<i64>> {
    let sql = match kind {
        "folder" => "SELECT workspace_id FROM workspace_folders WHERE id=?1",
        "table" => "SELECT workspace_id FROM workspace_tables WHERE id=?1",
        "document" => "SELECT workspace_id FROM workspace_documents WHERE id=?1",
        _ => return Ok(None),
    };
    let mut rows = repo.database.connect()?.query(sql, (id,)).await?;
    Ok(rows.next().await?.map(|row| row.get(0)).transpose()?)
}
pub async fn is_invitee(repo: &TursoTableRepository, id: &str, user: &str) -> Result<bool> {
    let mut rows=repo.database.connect()?.query("SELECT COUNT(*) FROM workspace_invitations WHERE id=?1 AND invited_user_id=?2 AND status='pending'",(id,user)).await?;
    Ok(rows.next().await?.unwrap().get::<i64>(0)? == 1)
}
