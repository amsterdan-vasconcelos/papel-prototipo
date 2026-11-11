pub(super) use super::workspace_names::ensure_workspace_slug_available;
use crate::features::{
    auth::domain::{Invitation, User},
    table::infra::TursoTableRepository,
};
use anyhow::{Result, anyhow, ensure};
#[path = "invitations/responses.rs"]
mod responses;
pub use responses::respond_invitation;

pub async fn create_invitation(
    repo: &TursoTableRepository,
    workspace: i64,
    inviter: &str,
    email: &str,
    now: i64,
) -> Result<String> {
    let c = repo.database.connect()?;
    let mut rows = c
        .query(
            "SELECT id FROM users WHERE email=?1 AND email_verified=1",
            (email,),
        )
        .await?;
    let invitee: String = rows
        .next()
        .await?
        .ok_or_else(|| anyhow!("usuário não encontrado"))?
        .get(0)?;
    drop(rows);
    ensure!(invitee != inviter, "não é possível convidar a si mesmo");
    ensure_workspace_slug_available(repo, workspace, &invitee).await?;
    let mut rows = c
        .query(
            "SELECT COUNT(*) FROM workspace_members WHERE workspace_id=?1 AND user_id=?2",
            (workspace, invitee.as_str()),
        )
        .await?;
    ensure!(
        rows.next().await?.unwrap().get::<i64>(0)? == 0,
        "usuário já é membro do workspace"
    );
    drop(rows);
    let mut rows=c.query("SELECT COUNT(*) FROM workspace_invitations WHERE workspace_id=?1 AND invited_user_id=?2 AND status='pending' AND expires_at>?3",(workspace,invitee.as_str(),now)).await?;
    ensure!(
        rows.next().await?.unwrap().get::<i64>(0)? == 0,
        "já existe um convite pendente"
    );
    let id = uuid::Uuid::new_v4().to_string();
    c.execute("INSERT INTO workspace_invitations(id,workspace_id,invited_by_user_id,invited_user_id,role,status,created_at,expires_at) VALUES(?1,?2,?3,?4,'viewer','pending',?5,?6)",(id.as_str(),workspace,inviter,invitee.as_str(),now,now+604800)).await?;
    Ok(id)
}

pub async fn invitations(
    repo: &TursoTableRepository,
    user: &str,
    now: i64,
) -> Result<Vec<Invitation>> {
    let c = repo.database.connect()?;
    let mut rows=c.query("SELECT i.id,i.workspace_id,w.name,u.id,u.name,u.email,u.email_verified,i.role,i.status,i.expires_at FROM workspace_invitations i JOIN workspaces w ON w.id=i.workspace_id JOIN users u ON u.id=i.invited_by_user_id WHERE i.invited_user_id=?1 AND i.status='pending' AND i.expires_at>?2 ORDER BY i.created_at DESC",(user,now)).await?;
    let mut items = Vec::new();
    while let Some(r) = rows.next().await? {
        items.push(Invitation {
            id: r.get(0)?,
            workspace_id: r.get(1)?,
            workspace_name: r.get(2)?,
            invited_by: User {
                id: r.get(3)?,
                name: r.get(4)?,
                email: r.get(5)?,
                email_verified: r.get::<i64>(6)? != 0,
            },
            role: r.get(7)?,
            status: r.get(8)?,
            expires_at: r.get(9)?,
        });
    }
    Ok(items)
}
