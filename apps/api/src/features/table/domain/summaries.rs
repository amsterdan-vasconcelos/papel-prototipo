use anyhow::{Result, bail};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Summary {
    pub income_cents: i64,
    pub expense_cents: i64,
    pub balance_cents: i64,
    pub can_summarize: bool,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub enum SummaryOperation {
    Sum,
    Count,
    Average,
    Minimum,
    Maximum,
}

impl SummaryOperation {
    pub fn key(self) -> &'static str {
        match self {
            Self::Sum => "sum",
            Self::Count => "count",
            Self::Average => "average",
            Self::Minimum => "minimum",
            Self::Maximum => "maximum",
        }
    }

    pub fn from_key(key: &str) -> Result<Self> {
        match key {
            "sum" => Ok(Self::Sum),
            "count" => Ok(Self::Count),
            "average" => Ok(Self::Average),
            "minimum" => Ok(Self::Minimum),
            "maximum" => Ok(Self::Maximum),
            _ => bail!("operação de resumo inválida"),
        }
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub enum ArithmeticOperator {
    Add,
    Subtract,
    Multiply,
    Divide,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum SummaryExpressionToken {
    Summary(i64),
    Operator(ArithmeticOperator),
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct SummaryDefinition {
    pub id: i64,
    pub title: String,
    pub source: SummarySource,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum SummarySource {
    Table {
        operation: SummaryOperation,
        value_column_id: i64,
        filter_column_id: Option<i64>,
        filter_value: String,
    },
    Formula {
        expression: Vec<SummaryExpressionToken>,
    },
}
