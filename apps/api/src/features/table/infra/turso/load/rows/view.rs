mod query;

use anyhow::Result;
use std::collections::HashMap;
use turso::Connection;

use crate::features::table::{
    app::interfaces::TableViewQuery,
    domain::{Column, TableRow},
};

pub(in crate::features::table::infra::turso::load) async fn load_view(
    connection: &Connection,
    table_id: i64,
    query: &TableViewQuery,
    columns: &[Column],
) -> Result<(Vec<TableRow>, i64)> {
    let total_rows = count_rows(connection, table_id).await?;
    let (sql, params) = query::row_query(table_id, query, columns);
    let mut results = connection
        .query(sql, turso::params_from_iter(params))
        .await?;
    let mut rows = Vec::new();
    let mut indexes = HashMap::new();
    while let Some(result) = results.next().await? {
        let id = result.get::<i64>(0)?;
        indexes.insert(id, rows.len());
        rows.push(TableRow {
            id,
            values: HashMap::new(),
        });
    }
    drop(results);
    super::load_cells(connection, table_id, &mut rows, &indexes).await?;
    Ok((rows, total_rows))
}

async fn count_rows(connection: &Connection, table_id: i64) -> Result<i64> {
    let mut count = connection
        .query(
            "SELECT COUNT(*) FROM ledger_rows WHERE table_id=?1",
            (table_id,),
        )
        .await?;
    Ok(count
        .next()
        .await?
        .map(|row| row.get::<i64>(0))
        .transpose()?
        .unwrap_or(0))
}
