use crate::features::table::infra::TursoTableRepository;
use anyhow::{Result, anyhow, ensure};

pub(super) async fn ensure_workspace_slug_available(
    repo: &TursoTableRepository,
    workspace: i64,
    user: &str,
) -> Result<()> {
    let connection = repo.database.connect()?;
    let mut rows = connection
        .query("SELECT name FROM workspaces WHERE id=?1", (workspace,))
        .await?;
    let name: String = rows
        .next()
        .await?
        .ok_or_else(|| anyhow!("workspace não encontrado"))?
        .get(0)?;
    drop(rows);
    let slug = api_contract::slugify(&name);
    let mut rows = connection.query(
        "SELECT w.name FROM workspaces w JOIN workspace_members m ON m.workspace_id=w.id WHERE m.user_id=?1 AND w.id<>?2",
        (user, workspace),
    ).await?;
    while let Some(row) = rows.next().await? {
        ensure!(
            api_contract::slugify(&row.get::<String>(0)?) != slug,
            "o usuário já tem um workspace com esse nome"
        );
    }
    Ok(())
}
