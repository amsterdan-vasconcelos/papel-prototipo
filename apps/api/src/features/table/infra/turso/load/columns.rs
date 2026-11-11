use anyhow::{Context, Result, anyhow};
use turso::Connection;

use crate::features::table::domain::{Column, ColumnFormulaToken, ColumnKind};

pub(in crate::features::table::infra::turso) async fn load(
    connection: &Connection,
    table_id: i64,
) -> Result<Vec<Column>> {
    let mut rows = connection
        .query(
            "SELECT id, name, kind, options_json FROM ledger_columns WHERE table_id = ?1 ORDER BY position, id",
            (table_id,),
        )
        .await?;
    let mut columns = Vec::new();
    while let Some(row) = rows.next().await? {
        let id = row.get::<i64>(0)?;
        let name = row.get::<String>(1)?;
        let kind_key = row.get::<String>(2)?;
        let options_json = row.get::<String>(3)?;
        let kind = parse_kind(&kind_key, &options_json)?;
        columns.push(Column::new(id, name, kind)?);
    }
    Ok(columns)
}

fn parse_kind(kind: &str, options: &str) -> Result<ColumnKind> {
    match kind {
        "text" => Ok(ColumnKind::Text),
        "number" => Ok(ColumnKind::Number),
        "currency" => Ok(ColumnKind::Currency),
        "select" => Ok(ColumnKind::Select {
            options: serde_json::from_str(options)
                .context("opções de coluna inválidas no banco")?,
        }),
        "formula" => Ok(ColumnKind::Formula {
            expression: serde_json::from_str::<Vec<ColumnFormulaToken>>(options)
                .context("fórmula de coluna inválida no banco")?,
        }),
        other => Err(anyhow!("tipo de coluna desconhecido: {other}")),
    }
}
