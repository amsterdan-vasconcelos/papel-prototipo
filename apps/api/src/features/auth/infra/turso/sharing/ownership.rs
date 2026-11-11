use super::invitations::ensure_workspace_slug_available;
use crate::features::table::infra::TursoTableRepository;
use anyhow::{Result, ensure};

pub async fn transfer_ownership(
    repo: &TursoTableRepository,
    workspace: i64,
    owner: &str,
    target: &str,
) -> Result<()> {
    ensure_workspace_slug_available(repo, workspace, target).await?;
    let changed = repo.database.connect()?.execute(
        "UPDATE workspace_members SET role=CASE WHEN user_id=?1 THEN 'owner' ELSE 'editor' END \
         WHERE workspace_id=?2 AND user_id IN (?1,?3) \
         AND EXISTS(SELECT 1 FROM workspace_members WHERE workspace_id=?2 AND user_id=?1 AND role='owner') \
         AND EXISTS(SELECT 1 FROM workspace_members WHERE workspace_id=?2 AND user_id=?3 AND role IN ('editor','viewer'))",
        (owner, workspace, target),
    ).await?;
    ensure!(
        changed == 2,
        "membro não encontrado ou transferência não permitida"
    );
    Ok(())
}
