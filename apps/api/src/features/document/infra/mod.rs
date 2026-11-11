mod turso;

use crate::features::{
    document::{app::interfaces::DocumentRepository, domain::Document},
    table::infra::TursoTableRepository,
};
use anyhow::Result;

#[async_trait::async_trait]
impl DocumentRepository for TursoTableRepository {
    async fn create(&self, workspace: i64, name: &str, folder: Option<i64>) -> Result<i64> {
        turso::create(self, workspace, name, folder).await
    }
    async fn entry_slug_available(
        &self,
        workspace: i64,
        slug: &str,
        except: Option<i64>,
    ) -> Result<bool> {
        crate::features::workspace::infra::document_slug_available(self, workspace, slug, except)
            .await
    }
    async fn get(&self, id: i64) -> Result<Document> {
        turso::get(self, id).await
    }
    async fn update(&self, id: i64, name: &str, content: &str) -> Result<()> {
        turso::update(self, id, name, content).await
    }
    async fn delete(&self, id: i64) -> Result<()> {
        turso::delete(self, id).await
    }
    async fn move_to(&self, id: i64, folder: Option<i64>) -> Result<()> {
        turso::move_to(self, id, folder).await
    }
}
