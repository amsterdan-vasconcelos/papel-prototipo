use anyhow::Result;

use super::TursoTableRepository;
use crate::features::table::domain::ColumnKind;

pub(super) async fn insert(
    repository: &TursoTableRepository,
    table_id: i64,
    position: i64,
    name: &str,
    kind: &ColumnKind,
) -> Result<i64> {
    let connection = repository.database.connect()?;
    let (key, options) = encode(kind)?;
    connection
        .execute(
            "UPDATE ledger_columns SET position = position + 1 WHERE table_id = ?1 AND position >= ?2",
            (table_id, position),
        )
        .await?;
    connection.execute(
        "INSERT INTO ledger_columns (table_id, name, kind, options_json, position) VALUES (?1, ?2, ?3, ?4, ?5)",
        (table_id, name, key, options.as_str(), position),
    ).await?;
    Ok(connection.last_insert_rowid())
}

pub(super) async fn update(
    repository: &TursoTableRepository,
    table_id: i64,
    id: i64,
    name: &str,
    kind: &ColumnKind,
) -> Result<()> {
    let connection = repository.database.connect()?;
    let (key, options) = encode(kind)?;
    connection
        .execute(
            "UPDATE ledger_columns SET name = ?1, kind = ?2, options_json = ?3 WHERE id = ?4 AND table_id = ?5",
            (name, key, options.as_str(), id, table_id),
        )
        .await?;
    Ok(())
}

pub(super) async fn delete(
    repository: &TursoTableRepository,
    table_id: i64,
    id: i64,
) -> Result<()> {
    let connection = repository.database.connect()?;
    let position = super::rows::helpers::entity_position(
        &connection,
        "ledger_columns",
        table_id,
        id,
        "a coluna",
    )
    .await?;
    connection
        .execute(
            "DELETE FROM ledger_summaries WHERE table_id = ?1 AND (value_column_id = ?2 OR filter_column_id = ?2)",
            (table_id, id),
        )
        .await?;
    connection
        .execute("DELETE FROM ledger_cells WHERE column_id = ?1", (id,))
        .await?;
    connection
        .execute(
            "DELETE FROM ledger_columns WHERE id = ?1 AND table_id = ?2",
            (id, table_id),
        )
        .await?;
    connection
        .execute(
            "UPDATE ledger_columns SET position = position - 1 WHERE table_id = ?1 AND position > ?2",
            (table_id, position),
        )
        .await?;
    Ok(())
}

fn encode(kind: &ColumnKind) -> Result<(&'static str, String)> {
    let key = match kind {
        ColumnKind::Text => "text",
        ColumnKind::Number => "number",
        ColumnKind::Currency => "currency",
        ColumnKind::Select { .. } => "select",
        ColumnKind::Formula { .. } => "formula",
    };
    let json = match kind {
        ColumnKind::Select { options } => serde_json::to_string(options)?,
        ColumnKind::Formula { expression } => serde_json::to_string(expression)?,
        _ => "[]".to_owned(),
    };
    Ok((key, json))
}
