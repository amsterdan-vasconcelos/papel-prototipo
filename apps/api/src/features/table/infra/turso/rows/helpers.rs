use anyhow::{Result, anyhow};
use turso::Connection;

pub(crate) async fn entity_position(
    connection: &Connection,
    table: &str,
    table_id: i64,
    id: i64,
    entity: &str,
) -> Result<i64> {
    if !matches!(table, "ledger_rows" | "ledger_columns") {
        return Err(anyhow!("tabela desconhecida"));
    }
    let mut rows = connection
        .query(
            &format!("SELECT position FROM {table} WHERE id = ?1 AND table_id = ?2"),
            (id, table_id),
        )
        .await?;
    let position = rows
        .next()
        .await?
        .ok_or_else(|| anyhow!("{entity} solicitada não existe"))?
        .get::<i64>(0)?;
    Ok(position)
}
