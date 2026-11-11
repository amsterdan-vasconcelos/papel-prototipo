pub(super) mod columns;
mod rows;
mod summaries;

use anyhow::Result;

use crate::features::table::app::interfaces::TableViewQuery;
use crate::features::table::domain::TableSnapshot;

use super::TursoTableRepository;

pub(super) async fn load_table(
    repository: &TursoTableRepository,
    table_id: i64,
) -> Result<TableSnapshot> {
    let connection = repository.database.connect()?;
    let columns = columns::load(&connection, table_id).await?;
    let rows = rows::load(&connection, table_id).await?;
    let mut snapshot = TableSnapshot::new(columns, rows);
    snapshot.summaries = summaries::load(&connection, table_id).await?;
    Ok(snapshot)
}

pub(super) async fn load_table_view(
    repository: &TursoTableRepository,
    table_id: i64,
    query: &TableViewQuery,
) -> Result<TableSnapshot> {
    let connection = repository.database.connect()?;
    let columns = columns::load(&connection, table_id).await?;
    let (rows, total_rows) = rows::load_view(&connection, table_id, query, &columns).await?;
    let mut snapshot = TableSnapshot::new(columns, rows);
    snapshot.total_rows = total_rows;
    snapshot.summaries = summaries::load(&connection, table_id).await?;
    Ok(snapshot)
}
