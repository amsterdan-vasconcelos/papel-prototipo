use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

#[derive(Debug, Clone, Default, Serialize, Deserialize, ToSchema)]
pub struct Summary {
    pub income_cents: i64,
    pub expense_cents: i64,
    pub balance_cents: i64,
    pub can_summarize: bool,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, ToSchema)]
pub enum SummaryOperation {
    Sum,
    Count,
    Average,
    Minimum,
    Maximum,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, ToSchema)]
pub enum ArithmeticOperator {
    Add,
    Subtract,
    Multiply,
    Divide,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, ToSchema)]
pub enum SummaryExpressionToken {
    Summary(i64),
    Operator(ArithmeticOperator),
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, ToSchema)]
pub struct SummaryDefinition {
    pub id: i64,
    pub title: String,
    pub source: SummarySource,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, ToSchema)]
pub enum SummarySource {
    Table {
        operation: SummaryOperation,
        value_column_id: i64,
        #[schema(required)]
        filter_column_id: Option<i64>,
        filter_value: String,
    },
    Formula {
        expression: Vec<SummaryExpressionToken>,
    },
}
