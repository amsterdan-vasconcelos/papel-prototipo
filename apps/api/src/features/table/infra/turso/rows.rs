use anyhow::{Result, anyhow};
pub(super) mod helpers;
use std::collections::HashMap;

use super::TursoTableRepository;

pub(super) async fn insert(
    repository: &TursoTableRepository,
    table_id: i64,
    position: i64,
) -> Result<i64> {
    let connection = repository.database.connect()?;
    connection
        .execute(
            "UPDATE ledger_rows SET position = position + 1 WHERE table_id = ?1 AND position >= ?2",
            (table_id, position),
        )
        .await?;
    connection
        .execute(
            "INSERT INTO ledger_rows (table_id, position) VALUES (?1, ?2)",
            (table_id, position),
        )
        .await?;
    Ok(connection.last_insert_rowid())
}

pub(super) async fn delete(
    repository: &TursoTableRepository,
    table_id: i64,
    id: i64,
) -> Result<()> {
    let connection = repository.database.connect()?;
    let position =
        helpers::entity_position(&connection, "ledger_rows", table_id, id, "a linha").await?;
    connection
        .execute("DELETE FROM ledger_cells WHERE row_id = ?1", (id,))
        .await?;
    connection
        .execute(
            "DELETE FROM ledger_rows WHERE id = ?1 AND table_id = ?2",
            (id, table_id),
        )
        .await?;
    connection
        .execute(
            "UPDATE ledger_rows SET position = position - 1 WHERE table_id = ?1 AND position > ?2",
            (table_id, position),
        )
        .await?;
    Ok(())
}

pub(super) async fn save(
    repository: &TursoTableRepository,
    table_id: i64,
    row_id: i64,
    values: HashMap<i64, String>,
) -> Result<()> {
    let connection = repository.database.connect()?;
    let mut rows = connection
        .query(
            "SELECT COUNT(*) FROM ledger_rows WHERE id = ?1 AND table_id = ?2",
            (row_id, table_id),
        )
        .await?;
    let belongs = rows
        .next()
        .await?
        .map(|row| row.get::<i64>(0))
        .transpose()?
        .unwrap_or(0)
        == 1;
    if !belongs {
        return Err(anyhow!("a linha solicitada não existe nesta tabela"));
    }
    for (column_id, value) in values {
        let mut columns = connection
            .query(
                "SELECT COUNT(*) FROM ledger_columns WHERE id = ?1 AND table_id = ?2",
                (column_id, table_id),
            )
            .await?;
        if columns.next().await?.unwrap().get::<i64>(0)? != 1 {
            return Err(anyhow!("a coluna solicitada não existe nesta tabela"));
        }
        connection
            .execute(
                "INSERT INTO ledger_cells (row_id, column_id, value) VALUES (?1, ?2, ?3)
             ON CONFLICT(row_id, column_id) DO UPDATE SET value = excluded.value",
                (row_id, column_id, value.as_str()),
            )
            .await?;
    }
    Ok(())
}
