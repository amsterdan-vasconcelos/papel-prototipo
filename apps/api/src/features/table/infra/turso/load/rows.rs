use anyhow::Result;
use std::collections::HashMap;
use turso::Connection;

use crate::features::table::domain::TableRow;

mod view;

pub(super) use view::load_view;

pub(super) async fn load(connection: &Connection, table_id: i64) -> Result<Vec<TableRow>> {
    let mut rows = connection
        .query(
            "SELECT id FROM ledger_rows WHERE table_id = ?1 ORDER BY position, id",
            (table_id,),
        )
        .await?;
    let mut entities = Vec::new();
    let mut indexes = HashMap::new();
    while let Some(row) = rows.next().await? {
        let id = row.get::<i64>(0)?;
        indexes.insert(id, entities.len());
        entities.push(TableRow {
            id,
            values: HashMap::new(),
        });
    }
    drop(rows);
    load_cells(connection, table_id, &mut entities, &indexes).await?;
    Ok(entities)
}

pub(super) async fn load_cells(
    connection: &Connection,
    table_id: i64,
    rows: &mut [TableRow],
    indexes: &HashMap<i64, usize>,
) -> Result<()> {
    let mut cells = connection
        .query("SELECT c.row_id, c.column_id, c.value FROM ledger_cells c JOIN ledger_rows r ON r.id = c.row_id WHERE r.table_id = ?1", (table_id,))
        .await?;
    while let Some(cell) = cells.next().await? {
        let row_id = cell.get::<i64>(0)?;
        let column_id = cell.get::<i64>(1)?;
        let value = cell.get::<String>(2)?;
        if let Some(index) = indexes.get(&row_id) {
            rows[*index].values.insert(column_id, value);
        }
    }
    Ok(())
}
