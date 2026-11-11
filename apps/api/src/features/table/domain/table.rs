use serde::{Deserialize, Serialize};
use std::collections::HashMap;

use super::{Column, Summary};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TableRow {
    pub id: i64,
    pub values: HashMap<i64, String>,
}

impl TableRow {
    pub fn value(&self, column_id: i64) -> &str {
        self.values
            .get(&column_id)
            .map(String::as_str)
            .unwrap_or("")
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TableSnapshot {
    pub columns: Vec<Column>,
    pub rows: Vec<TableRow>,
    pub total_rows: i64,
    pub summary: Summary,
    pub summaries: Vec<super::SummaryDefinition>,
}

impl TableSnapshot {
    pub fn new(columns: Vec<Column>, rows: Vec<TableRow>) -> Self {
        let summary = super::summary_calculation::calculate_summary(&columns, &rows);
        let total_rows = rows.len() as i64;
        Self {
            columns,
            rows,
            total_rows,
            summary,
            summaries: Vec::new(),
        }
    }
}
