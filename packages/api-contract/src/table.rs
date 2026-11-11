use super::summary::{ArithmeticOperator, Summary, SummaryDefinition};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use utoipa::ToSchema;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, ToSchema)]
pub enum ColumnKind {
    Text,
    Number,
    Currency,
    Select { options: Vec<String> },
    Formula { expression: Vec<ColumnFormulaToken> },
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, ToSchema)]
pub enum ColumnFormulaToken {
    Column(i64),
    Operator(ArithmeticOperator),
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, ToSchema)]
pub struct Column {
    pub id: i64,
    pub name: String,
    pub kind: ColumnKind,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, ToSchema)]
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

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct TableSnapshot {
    pub columns: Vec<Column>,
    pub rows: Vec<TableRow>,
    pub total_rows: i64,
    pub summary: Summary,
    pub summaries: Vec<SummaryDefinition>,
}
