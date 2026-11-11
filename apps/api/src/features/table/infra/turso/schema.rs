use anyhow::Result;
use turso::{Connection, Database};
mod migrations;
mod workspaces;

pub(super) async fn initialize(database: &Database) -> Result<()> {
    let connection = database.connect()?;
    create_tables(&connection).await?;
    migrations::ensure_summary_schema(&connection).await?;
    if column_count(&connection).await? == 0 {
        super::seed::example_table(&connection).await?;
    }
    Ok(())
}

async fn create_tables(connection: &Connection) -> Result<()> {
    for statement in [
        "CREATE TABLE IF NOT EXISTS ledger_columns (
            id INTEGER PRIMARY KEY AUTOINCREMENT, table_id INTEGER NOT NULL DEFAULT 1, name TEXT NOT NULL,
            kind TEXT NOT NULL, options_json TEXT NOT NULL DEFAULT '[]', position INTEGER NOT NULL
        )",
        "CREATE TABLE IF NOT EXISTS ledger_rows (
            id INTEGER PRIMARY KEY AUTOINCREMENT, table_id INTEGER NOT NULL DEFAULT 1, position INTEGER NOT NULL
        )",
        "CREATE TABLE IF NOT EXISTS ledger_cells (
            row_id INTEGER NOT NULL, column_id INTEGER NOT NULL,
            value TEXT NOT NULL DEFAULT '', PRIMARY KEY (row_id, column_id)
        )",
        "CREATE TABLE IF NOT EXISTS ledger_summaries (
            id INTEGER PRIMARY KEY AUTOINCREMENT, table_id INTEGER NOT NULL DEFAULT 1, title TEXT NOT NULL, operation TEXT NOT NULL,
            value_column_id INTEGER NOT NULL, filter_column_id INTEGER NOT NULL DEFAULT 0,
            filter_value TEXT NOT NULL DEFAULT '', position INTEGER NOT NULL,
            source_kind TEXT NOT NULL DEFAULT 'table', expression_json TEXT NOT NULL DEFAULT '[]'
        )",
    ] {
        connection.execute(statement, ()).await?;
    }
    workspaces::create_workspace_tables(connection).await?;
    migrations::ensure_scoped_columns(connection).await?;
    Ok(())
}

async fn column_count(connection: &Connection) -> Result<i64> {
    let mut rows = connection
        .query("SELECT COUNT(*) FROM ledger_columns", ())
        .await?;
    let count = rows
        .next()
        .await?
        .map(|row| row.get::<i64>(0))
        .transpose()?
        .unwrap_or(0);
    Ok(count)
}
