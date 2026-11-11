use crate::features::table::infra::TursoTableRepository;
use anyhow::{Result, anyhow};

pub async fn respond_invitation(
    repo: &TursoTableRepository,
    id: &str,
    user: &str,
    accept: bool,
    now: i64,
) -> Result<()> {
    let c = repo.database.connect()?;
    let mut rows=c.query("SELECT workspace_id FROM workspace_invitations WHERE id=?1 AND invited_user_id=?2 AND status='pending' AND expires_at>?3",(id,user,now)).await?;
    let workspace: i64 = rows
        .next()
        .await?
        .ok_or_else(|| anyhow!("convite não encontrado ou expirado"))?
        .get(0)?;
    drop(rows);
    if accept {
        super::ensure_workspace_slug_available(repo, workspace, user).await?;
    }
    let status = if accept { "accepted" } else { "declined" };
    c.execute(
        "UPDATE workspace_invitations SET status=?1,responded_at=?2 WHERE id=?3",
        (status, now, id),
    )
    .await?;
    if accept {
        c.execute("INSERT INTO workspace_members(workspace_id,user_id,role,joined_at) VALUES(?1,?2,'viewer',?3)",(workspace,user,now)).await?;
    }
    Ok(())
}
