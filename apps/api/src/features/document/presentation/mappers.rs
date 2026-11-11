use crate::features::document::domain::Document;

impl From<Document> for api_contract::Document {
    fn from(value: Document) -> Self {
        Self {
            id: value.id,
            workspace_id: value.workspace_id,
            folder_id: value.folder_id,
            name: value.name,
            content: value.content,
            position: value.position,
        }
    }
}
