use anyhow::{Context, Result};
use turso::Connection;

use crate::features::table::domain::{
    SummaryDefinition, SummaryExpressionToken, SummaryOperation, SummarySource,
};

pub(super) async fn load(connection: &Connection, table_id: i64) -> Result<Vec<SummaryDefinition>> {
    let mut rows = connection
        .query(
            "SELECT id, title, operation, value_column_id, filter_column_id, filter_value,
                source_kind, expression_json FROM ledger_summaries WHERE table_id = ?1 ORDER BY position, id",
            (table_id,),
        )
        .await?;
    let mut summaries = Vec::new();
    while let Some(row) = rows.next().await? {
        let source = parse_source(&row)?;
        summaries.push(SummaryDefinition {
            id: row.get::<i64>(0)?,
            title: row.get::<String>(1)?,
            source,
        });
    }
    Ok(summaries)
}

fn parse_source(row: &turso::Row) -> Result<SummarySource> {
    if row.get::<String>(6)? == "formula" {
        return Ok(SummarySource::Formula {
            expression: serde_json::from_str::<Vec<SummaryExpressionToken>>(&row.get::<String>(7)?)
                .context("fórmula de resumo inválida no banco")?,
        });
    }
    let filter_column_id = row.get::<i64>(4)?;
    Ok(SummarySource::Table {
        operation: SummaryOperation::from_key(&row.get::<String>(2)?)?,
        value_column_id: row.get::<i64>(3)?,
        filter_column_id: (filter_column_id != 0).then_some(filter_column_id),
        filter_value: row.get::<String>(5)?,
    })
}
