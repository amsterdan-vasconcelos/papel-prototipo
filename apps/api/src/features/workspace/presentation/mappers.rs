use crate::features::workspace::domain;

impl From<domain::Workspace> for api_contract::Workspace {
    fn from(value: domain::Workspace) -> Self {
        Self {
            id: value.id,
            name: value.name,
            owner_id: value.owner_id,
        }
    }
}

impl From<domain::WorkspaceOverview> for api_contract::WorkspaceOverview {
    fn from(value: domain::WorkspaceOverview) -> Self {
        Self {
            workspace: value.workspace.into(),
            folders: value
                .folders
                .into_iter()
                .map(|folder| api_contract::ExplorerNode {
                    id: folder.id,
                    name: folder.name,
                    parent_id: folder.parent_id,
                    position: folder.position,
                })
                .collect(),
            tables: value
                .tables
                .into_iter()
                .map(|table| api_contract::ExplorerEntry {
                    id: table.id,
                    name: table.name,
                    folder_id: table.folder_id,
                    position: table.position,
                })
                .collect(),
            documents: value
                .documents
                .into_iter()
                .map(|document| api_contract::ExplorerDocument {
                    id: document.id,
                    name: document.name,
                    folder_id: document.folder_id,
                    position: document.position,
                })
                .collect(),
        }
    }
}
