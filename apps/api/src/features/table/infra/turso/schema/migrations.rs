use anyhow::Result;
use turso::Connection;
#[path = "migrations/name_constraints.rs"]
mod name_constraints;

pub(super) async fn ensure_scoped_columns(connection: &Connection) -> Result<()> {
    for table in ["ledger_columns", "ledger_rows", "ledger_summaries"] {
        let mut rows = connection
            .query(&format!("PRAGMA table_info({table})"), ())
            .await?;
        let mut exists = false;
        while let Some(row) = rows.next().await? {
            exists |= row.get::<String>(1)? == "table_id";
        }
        drop(rows);
        if !exists {
            connection
                .execute(
                    &format!("ALTER TABLE {table} ADD COLUMN table_id INTEGER NOT NULL DEFAULT 1"),
                    (),
                )
                .await?;
        }
    }
    name_constraints::ensure(connection).await?;
    Ok(())
}

pub(super) async fn ensure_summary_schema(connection: &Connection) -> Result<()> {
    let mut rows = connection
        .query("PRAGMA table_info(ledger_summaries)", ())
        .await?;
    let mut names = Vec::new();
    while let Some(row) = rows.next().await? {
        names.push(row.get::<String>(1)?);
    }
    drop(rows);
    ensure_column(
        connection,
        &names,
        "source_kind",
        "source_kind TEXT NOT NULL DEFAULT 'table'",
    )
    .await?;
    ensure_column(
        connection,
        &names,
        "expression_json",
        "expression_json TEXT NOT NULL DEFAULT '[]'",
    )
    .await
}

async fn ensure_column(
    connection: &Connection,
    names: &[String],
    name: &str,
    definition: &str,
) -> Result<()> {
    if !names.iter().any(|column| column == name) {
        connection
            .execute(
                &format!("ALTER TABLE ledger_summaries ADD COLUMN {definition}"),
                (),
            )
            .await?;
    }
    Ok(())
}
