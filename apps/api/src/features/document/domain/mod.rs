#[derive(Debug, Clone)]
pub struct Document {
    pub id: i64,
    pub workspace_id: i64,
    pub folder_id: Option<i64>,
    pub name: String,
    pub content: String,
    pub position: i64,
}
