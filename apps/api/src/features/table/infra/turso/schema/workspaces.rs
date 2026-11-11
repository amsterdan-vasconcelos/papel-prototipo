use anyhow::Result;
use turso::Connection;

pub(super) async fn create_workspace_tables(connection: &Connection) -> Result<()> {
    for sql in [
        "CREATE TABLE IF NOT EXISTS workspaces (id INTEGER PRIMARY KEY AUTOINCREMENT, name TEXT NOT NULL, created_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP)",
        "CREATE TABLE IF NOT EXISTS workspace_folders (id INTEGER PRIMARY KEY AUTOINCREMENT, workspace_id INTEGER NOT NULL, parent_id INTEGER, name TEXT NOT NULL, position INTEGER NOT NULL DEFAULT 0)",
        "CREATE TABLE IF NOT EXISTS workspace_tables (id INTEGER PRIMARY KEY AUTOINCREMENT, workspace_id INTEGER NOT NULL, folder_id INTEGER, name TEXT NOT NULL, position INTEGER NOT NULL DEFAULT 0)",
        "CREATE TABLE IF NOT EXISTS workspace_documents (id INTEGER PRIMARY KEY AUTOINCREMENT, workspace_id INTEGER NOT NULL, folder_id INTEGER, name TEXT NOT NULL, content TEXT NOT NULL DEFAULT '', position INTEGER NOT NULL DEFAULT 0)",
    ] {
        connection.execute(sql, ()).await?;
    }
    let mut rows = connection
        .query("SELECT COUNT(*) FROM workspaces", ())
        .await?;
    let count = rows
        .next()
        .await?
        .map(|row| row.get::<i64>(0))
        .transpose()?
        .unwrap_or(0);
    if count == 0 {
        connection
            .execute("INSERT INTO workspaces (name) VALUES ('Meu workspace')", ())
            .await?;
        connection
            .execute(
                "INSERT INTO workspace_tables (workspace_id, name) VALUES (1, 'Tabela')",
                (),
            )
            .await?;
    }
    Ok(())
}
