pub use crate::features::workspace::domain::{Workspace, WorkspaceOverview};
use anyhow::Result;

#[async_trait::async_trait]
pub trait WorkspaceRepository: Send + Sync {
    async fn workspaces(&self, user_id: &str) -> Result<Vec<Workspace>>;
    async fn create_workspace(&self, user_id: &str, name: &str) -> Result<i64>;
    async fn rename_workspace(&self, user_id: &str, id: i64, name: &str) -> Result<()>;
    async fn workspace_slug_available(
        &self,
        user_id: &str,
        slug: &str,
        except: Option<i64>,
    ) -> Result<bool>;
    async fn entry_slug_available(
        &self,
        workspace_id: i64,
        slug: &str,
        except: Option<(&str, i64)>,
    ) -> Result<bool>;
    async fn entry_workspace_id(&self, kind: &str, id: i64) -> Result<i64>;
    async fn delete_workspace(&self, id: i64) -> Result<()>;
    async fn overview(&self, workspace_id: i64) -> Result<WorkspaceOverview>;
    async fn create_folder(
        &self,
        workspace_id: i64,
        name: &str,
        parent_id: Option<i64>,
    ) -> Result<i64>;
    async fn create_table(
        &self,
        workspace_id: i64,
        name: &str,
        folder_id: Option<i64>,
    ) -> Result<i64>;
    async fn rename_folder(&self, id: i64, name: &str) -> Result<()>;
    async fn delete_folder(&self, id: i64) -> Result<()>;
    async fn move_folder(&self, id: i64, parent_id: Option<i64>) -> Result<()>;
    async fn rename_table(&self, id: i64, name: &str) -> Result<()>;
    async fn delete_table(&self, id: i64) -> Result<()>;
    async fn move_table(&self, id: i64, folder_id: Option<i64>) -> Result<()>;
}
