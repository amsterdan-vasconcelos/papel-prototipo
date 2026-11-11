#[derive(Debug, Clone)]
pub struct Workspace {
    pub id: i64,
    pub name: String,
    pub owner_id: String,
}

#[derive(Debug, Clone)]
pub struct Folder {
    pub id: i64,
    pub name: String,
    pub parent_id: Option<i64>,
    pub position: i64,
}

#[derive(Debug, Clone)]
pub struct TableEntry {
    pub id: i64,
    pub name: String,
    pub folder_id: Option<i64>,
    pub position: i64,
}

#[derive(Debug, Clone)]
pub struct DocumentEntry {
    pub id: i64,
    pub name: String,
    pub folder_id: Option<i64>,
    pub position: i64,
}

#[derive(Debug, Clone)]
pub struct WorkspaceOverview {
    pub workspace: Workspace,
    pub folders: Vec<Folder>,
    pub tables: Vec<TableEntry>,
    pub documents: Vec<DocumentEntry>,
}
