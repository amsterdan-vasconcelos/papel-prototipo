use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct Workspace {
    pub id: i64,
    pub name: String,
    pub owner_id: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct ExplorerNode {
    pub id: i64,
    pub name: String,
    #[schema(required)]
    pub parent_id: Option<i64>,
    pub position: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct ExplorerEntry {
    pub id: i64,
    pub name: String,
    #[schema(required)]
    pub folder_id: Option<i64>,
    pub position: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct WorkspaceOverview {
    pub workspace: Workspace,
    pub folders: Vec<ExplorerNode>,
    pub tables: Vec<ExplorerEntry>,
    pub documents: Vec<super::ExplorerDocument>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct CreateWorkspace {
    pub name: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct CreateFolder {
    pub name: String,
    #[schema(required)]
    pub parent_id: Option<i64>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct CreateTable {
    pub name: String,
    #[schema(required)]
    pub folder_id: Option<i64>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct RenameEntry {
    pub name: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct MoveFolder {
    #[schema(required)]
    pub parent_id: Option<i64>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct MoveTable {
    #[schema(required)]
    pub folder_id: Option<i64>,
}
