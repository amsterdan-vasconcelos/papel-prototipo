use anyhow::Result;

use crate::features::table::{
    app::interfaces::{TableRepository, TableViewQuery},
    domain::{Column, ColumnKind, SummaryDefinition, TableSnapshot},
};

use super::TursoTableRepository;

#[async_trait::async_trait]
impl TableRepository for TursoTableRepository {
    async fn load_table(&self, table_id: i64) -> Result<TableSnapshot> {
        super::load::load_table(self, table_id).await
    }

    async fn load_columns(&self, table_id: i64) -> Result<Vec<Column>> {
        let connection = self.database.connect()?;
        super::load::columns::load(&connection, table_id).await
    }

    async fn load_table_view(
        &self,
        table_id: i64,
        query: &TableViewQuery,
    ) -> Result<TableSnapshot> {
        super::load::load_table_view(self, table_id, query).await
    }

    async fn insert_column(
        &self,
        table_id: i64,
        position: i64,
        name: &str,
        kind: &ColumnKind,
    ) -> Result<i64> {
        super::columns::insert(self, table_id, position, name, kind).await
    }

    async fn update_column(
        &self,
        table_id: i64,
        id: i64,
        name: &str,
        kind: &ColumnKind,
    ) -> Result<()> {
        super::columns::update(self, table_id, id, name, kind).await
    }

    async fn delete_column(&self, table_id: i64, id: i64) -> Result<()> {
        super::columns::delete(self, table_id, id).await
    }

    async fn insert_row(&self, table_id: i64, position: i64) -> Result<i64> {
        super::rows::insert(self, table_id, position).await
    }

    async fn delete_row(&self, table_id: i64, id: i64) -> Result<()> {
        super::rows::delete(self, table_id, id).await
    }

    async fn save_row(
        &self,
        table_id: i64,
        row_id: i64,
        values: std::collections::HashMap<i64, String>,
    ) -> Result<()> {
        super::rows::save(self, table_id, row_id, values).await
    }

    async fn insert_summary(&self, table_id: i64, summary: &SummaryDefinition) -> Result<i64> {
        super::summaries::insert(self, table_id, summary).await
    }

    async fn delete_summary(&self, table_id: i64, id: i64) -> Result<()> {
        super::summaries::delete(self, table_id, id).await
    }
}
