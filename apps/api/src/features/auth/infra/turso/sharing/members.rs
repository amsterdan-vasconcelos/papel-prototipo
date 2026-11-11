use crate::features::{
    auth::domain::{Member, User},
    table::infra::TursoTableRepository,
};
use anyhow::{Result, anyhow, ensure};

pub async fn change_role(
    repo: &TursoTableRepository,
    workspace: i64,
    target: &str,
    role: &str,
) -> Result<()> {
    ensure!(
        role == "viewer" || role == "editor",
        "papel deve ser viewer ou editor"
    );
    let c = repo.database.connect()?;
    let mut rows = c
        .query(
            "SELECT role FROM workspace_members WHERE workspace_id=?1 AND user_id=?2",
            (workspace, target),
        )
        .await?;
    let current: String = rows
        .next()
        .await?
        .ok_or_else(|| anyhow!("membro não encontrado"))?
        .get(0)?;
    ensure!(current != "owner", "o papel do owner não pode ser alterado");
    drop(rows);
    c.execute(
        "UPDATE workspace_members SET role=?1 WHERE workspace_id=?2 AND user_id=?3",
        (role, workspace, target),
    )
    .await?;
    Ok(())
}
pub async fn remove_member(
    repo: &TursoTableRepository,
    workspace: i64,
    target: &str,
) -> Result<()> {
    let c = repo.database.connect()?;
    let mut rows = c
        .query(
            "SELECT role FROM workspace_members WHERE workspace_id=?1 AND user_id=?2",
            (workspace, target),
        )
        .await?;
    let role: String = rows
        .next()
        .await?
        .ok_or_else(|| anyhow!("membro não encontrado"))?
        .get(0)?;
    ensure!(
        role != "owner",
        "transfira a propriedade antes de remover o owner"
    );
    drop(rows);
    c.execute(
        "DELETE FROM workspace_members WHERE workspace_id=?1 AND user_id=?2",
        (workspace, target),
    )
    .await?;
    Ok(())
}
pub async fn members(repo: &TursoTableRepository, workspace: i64) -> Result<Vec<Member>> {
    let c = repo.database.connect()?;
    let mut rows=c.query("SELECT u.id,u.name,u.email,u.email_verified,m.role FROM workspace_members m JOIN users u ON u.id=m.user_id WHERE m.workspace_id=?1 ORDER BY CASE m.role WHEN 'owner' THEN 0 WHEN 'editor' THEN 1 ELSE 2 END,u.name",(workspace,)).await?;
    let mut result = Vec::new();
    while let Some(r) = rows.next().await? {
        result.push(Member {
            user: User {
                id: r.get(0)?,
                name: r.get(1)?,
                email: r.get(2)?,
                email_verified: r.get::<i64>(3)? != 0,
            },
            role: r.get(4)?,
        });
    }
    Ok(result)
}
