use crate::features::table::infra::TursoTableRepository;
use anyhow::Result;

pub async fn workspace_slug_available(
    repo: &TursoTableRepository,
    user: &str,
    slug: &str,
    except: Option<i64>,
) -> Result<bool> {
    let mut rows = repo.database.connect()?.query(
        "SELECT w.id,w.name FROM workspaces w JOIN workspace_members m ON m.workspace_id=w.id WHERE m.user_id=?1",
        (user,),
    ).await?;
    while let Some(row) = rows.next().await? {
        if Some(row.get::<i64>(0)?) != except
            && api_contract::slugify(&row.get::<String>(1)?) == slug
        {
            return Ok(false);
        }
    }
    Ok(true)
}

pub async fn entry_slug_available(
    repo: &TursoTableRepository,
    workspace: i64,
    slug: &str,
    except: Option<(&str, i64)>,
) -> Result<bool> {
    let mut rows = repo.database.connect()?.query(
        "SELECT id,name,kind FROM (SELECT id,name,'folder' AS kind FROM workspace_folders WHERE workspace_id=?1 UNION ALL SELECT id,name,'table' FROM workspace_tables WHERE workspace_id=?1 UNION ALL SELECT id,name,'document' FROM workspace_documents WHERE workspace_id=?1)",
        (workspace,),
    ).await?;
    while let Some(row) = rows.next().await? {
        let identity = (row.get::<String>(2)?, row.get::<i64>(0)?);
        if Some((identity.0.as_str(), identity.1)) == except
            || api_contract::slugify(&row.get::<String>(1)?) != slug
        {
            continue;
        }
        return Ok(false);
    }
    Ok(true)
}

pub async fn entry_workspace_id(repo: &TursoTableRepository, kind: &str, id: i64) -> Result<i64> {
    let table = match kind {
        "folder" => "workspace_folders",
        "table" => "workspace_tables",
        _ => anyhow::bail!("tipo de item inválido"),
    };
    let mut rows = repo
        .database
        .connect()?
        .query(
            &format!("SELECT workspace_id FROM {table} WHERE id=?1"),
            (id,),
        )
        .await?;
    Ok(rows
        .next()
        .await?
        .ok_or_else(|| anyhow::anyhow!("item não encontrado"))?
        .get(0)?)
}
