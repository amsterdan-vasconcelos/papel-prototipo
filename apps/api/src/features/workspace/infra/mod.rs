mod catalog;
mod entries;
mod names;

use crate::features::{
    table::infra::TursoTableRepository,
    workspace::app::interfaces::{Workspace, WorkspaceOverview, WorkspaceRepository},
};
use anyhow::Result;

pub(crate) async fn document_slug_available(
    repo: &TursoTableRepository,
    workspace: i64,
    slug: &str,
    except: Option<i64>,
) -> Result<bool> {
    names::entry_slug_available(repo, workspace, slug, except.map(|id| ("document", id))).await
}

#[async_trait::async_trait]
impl WorkspaceRepository for TursoTableRepository {
    async fn workspaces(&self, user_id: &str) -> Result<Vec<Workspace>> {
        catalog::workspaces(self, user_id).await
    }
    async fn create_workspace(&self, user_id: &str, name: &str) -> Result<i64> {
        catalog::create(self, user_id, name).await
    }
    async fn rename_workspace(&self, user: &str, id: i64, name: &str) -> Result<()> {
        catalog::rename(self, user, id, name).await
    }
    async fn workspace_slug_available(
        &self,
        user: &str,
        slug: &str,
        except: Option<i64>,
    ) -> Result<bool> {
        names::workspace_slug_available(self, user, slug, except).await
    }
    async fn entry_slug_available(
        &self,
        workspace: i64,
        slug: &str,
        except: Option<(&str, i64)>,
    ) -> Result<bool> {
        names::entry_slug_available(self, workspace, slug, except).await
    }
    async fn entry_workspace_id(&self, kind: &str, id: i64) -> Result<i64> {
        names::entry_workspace_id(self, kind, id).await
    }
    async fn delete_workspace(&self, id: i64) -> Result<()> {
        catalog::delete(self, id).await
    }
    async fn overview(&self, id: i64) -> Result<WorkspaceOverview> {
        catalog::overview(self, id).await
    }
    async fn create_folder(&self, id: i64, name: &str, parent: Option<i64>) -> Result<i64> {
        entries::folders::create(self, id, name, parent).await
    }
    async fn create_table(&self, id: i64, name: &str, folder: Option<i64>) -> Result<i64> {
        entries::tables::create(self, id, name, folder).await
    }
    async fn rename_folder(&self, id: i64, name: &str) -> Result<()> {
        entries::folders::rename(self, id, name).await
    }
    async fn delete_folder(&self, id: i64) -> Result<()> {
        entries::folders::delete(self, id).await
    }
    async fn move_folder(&self, id: i64, parent: Option<i64>) -> Result<()> {
        entries::folders::move_to(self, id, parent).await
    }
    async fn rename_table(&self, id: i64, name: &str) -> Result<()> {
        entries::tables::rename(self, id, name).await
    }
    async fn delete_table(&self, id: i64) -> Result<()> {
        entries::tables::delete(self, id).await
    }
    async fn move_table(&self, id: i64, folder: Option<i64>) -> Result<()> {
        entries::tables::move_to(self, id, folder).await
    }
}
