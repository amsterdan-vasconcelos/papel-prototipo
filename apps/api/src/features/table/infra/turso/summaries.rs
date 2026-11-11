use anyhow::{Result, anyhow};

use super::TursoTableRepository;
use crate::features::table::domain::{SummaryDefinition, SummarySource};

pub(super) async fn insert(
    repository: &TursoTableRepository,
    table_id: i64,
    summary: &SummaryDefinition,
) -> Result<i64> {
    let connection = repository.database.connect()?;
    let position = next_position(&connection, table_id).await?;
    let (kind, operation, value_id, filter_id, filter_value, expression) = match &summary.source {
        SummarySource::Table {
            operation,
            value_column_id,
            filter_column_id,
            filter_value,
        } => (
            "table",
            operation.key(),
            *value_column_id,
            filter_column_id.unwrap_or(0),
            filter_value.as_str(),
            "[]".to_owned(),
        ),
        SummarySource::Formula { expression } => (
            "formula",
            "sum",
            0,
            0,
            "",
            serde_json::to_string(expression)?,
        ),
    };
    connection.execute(
        "INSERT INTO ledger_summaries (table_id, title, operation, value_column_id, filter_column_id,
         filter_value, position, source_kind, expression_json) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
        (table_id, summary.title.as_str(), operation, value_id, filter_id, filter_value, position, kind, expression.as_str()),
    ).await?;
    Ok(connection.last_insert_rowid())
}

pub(super) async fn delete(
    repository: &TursoTableRepository,
    table_id: i64,
    id: i64,
) -> Result<()> {
    let connection = repository.database.connect()?;
    connection
        .execute(
            "DELETE FROM ledger_summaries WHERE id = ?1 AND table_id = ?2",
            (id, table_id),
        )
        .await?;
    Ok(())
}

async fn next_position(connection: &turso::Connection, table_id: i64) -> Result<i64> {
    let mut rows = connection
        .query(
            "SELECT COALESCE(MAX(position), -1) + 1 FROM ledger_summaries WHERE table_id = ?1",
            (table_id,),
        )
        .await?;
    rows.next()
        .await?
        .ok_or_else(|| anyhow!("não foi possível obter a posição do resumo"))?
        .get::<i64>(0)
        .map_err(Into::into)
}
