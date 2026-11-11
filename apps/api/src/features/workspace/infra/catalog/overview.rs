use crate::features::table::infra::TursoTableRepository;
use crate::features::workspace::domain::{
    DocumentEntry, Folder, TableEntry, Workspace, WorkspaceOverview,
};
use anyhow::{Result, anyhow};

pub(crate) async fn overview(repo: &TursoTableRepository, id: i64) -> Result<WorkspaceOverview> {
    let c = repo.database.connect()?;
    let mut rows = c
        .query("SELECT id,name,(SELECT user_id FROM workspace_members WHERE workspace_id=workspaces.id AND role='owner') FROM workspaces WHERE id=?1", (id,))
        .await?;
    let row = rows
        .next()
        .await?
        .ok_or_else(|| anyhow!("workspace não encontrado"))?;
    let workspace = Workspace {
        id: row.get(0)?,
        name: row.get(1)?,
        owner_id: row.get(2)?,
    };
    drop(rows);
    let mut rows=c.query("SELECT id,name,parent_id,position FROM workspace_folders WHERE workspace_id=?1 ORDER BY position,id",(id,)).await?;
    let mut folders = Vec::new();
    while let Some(row) = rows.next().await? {
        folders.push(Folder {
            id: row.get(0)?,
            name: row.get(1)?,
            parent_id: row.get(2)?,
            position: row.get(3)?,
        });
    }
    drop(rows);
    let mut rows=c.query("SELECT id,name,folder_id,position FROM workspace_tables WHERE workspace_id=?1 ORDER BY position,id",(id,)).await?;
    let mut tables = Vec::new();
    while let Some(row) = rows.next().await? {
        tables.push(TableEntry {
            id: row.get(0)?,
            name: row.get(1)?,
            folder_id: row.get(2)?,
            position: row.get(3)?,
        });
    }
    drop(rows);
    let mut rows=c.query("SELECT id,name,folder_id,position FROM workspace_documents WHERE workspace_id=?1 ORDER BY position,id",(id,)).await?;
    let mut documents = Vec::new();
    while let Some(row) = rows.next().await? {
        documents.push(DocumentEntry {
            id: row.get(0)?,
            name: row.get(1)?,
            folder_id: row.get(2)?,
            position: row.get(3)?,
        });
    }
    Ok(WorkspaceOverview {
        workspace,
        folders,
        tables,
        documents,
    })
}
