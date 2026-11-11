use anyhow::Result;
use std::collections::HashMap;

use crate::features::table::domain::{Column, ColumnKind, SummaryDefinition, TableSnapshot};

#[derive(Debug, Clone)]
pub struct TableViewQuery {
    pub sort_column_id: Option<i64>,
    pub sort_direction: Option<String>,
    pub filters: Vec<TableFilter>,
}

#[derive(Debug, Clone)]
pub struct TableViewRequest {
    pub sort_column_name: Option<String>,
    pub sort_direction: Option<String>,
    pub filters: Vec<TableFilterName>,
}

#[derive(Debug, Clone)]
pub struct TableFilterName {
    pub column_name: String,
    pub value: String,
}

#[derive(Debug, Clone)]
pub struct TableFilter {
    pub column_id: i64,
    pub value: String,
}

#[async_trait::async_trait]
pub trait TableRepository: Send + Sync {
    async fn load_table(&self, table_id: i64) -> Result<TableSnapshot>;
    async fn load_columns(&self, table_id: i64) -> Result<Vec<Column>>;
    async fn load_table_view(&self, table_id: i64, query: &TableViewQuery)
    -> Result<TableSnapshot>;
    async fn insert_column(
        &self,
        table_id: i64,
        position: i64,
        name: &str,
        kind: &ColumnKind,
    ) -> Result<i64>;
    async fn update_column(
        &self,
        table_id: i64,
        id: i64,
        name: &str,
        kind: &ColumnKind,
    ) -> Result<()>;
    async fn insert_row(&self, table_id: i64, position: i64) -> Result<i64>;
    async fn delete_row(&self, table_id: i64, id: i64) -> Result<()>;
    async fn delete_column(&self, table_id: i64, id: i64) -> Result<()>;
    async fn insert_summary(&self, table_id: i64, summary: &SummaryDefinition) -> Result<i64>;
    async fn delete_summary(&self, table_id: i64, id: i64) -> Result<()>;
    async fn save_row(
        &self,
        table_id: i64,
        row_id: i64,
        values: HashMap<i64, String>,
    ) -> Result<()>;
}
