use crate::{ColumnKind, SummarySource};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct InsertColumn {
    pub position: i64,
    pub name: String,
    pub kind: ColumnKind,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct UpdateColumn {
    pub id: i64,
    pub name: String,
    pub kind: ColumnKind,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct InsertRow {
    pub position: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct UpdateCell {
    pub row_id: i64,
    pub column_id: i64,
    pub value: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct InsertSummary {
    pub title: String,
    pub source: SummarySource,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct EntityId {
    pub id: i64,
}
