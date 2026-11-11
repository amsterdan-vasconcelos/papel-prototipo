use crate::features::document::domain::Document;
use anyhow::Result;

#[async_trait::async_trait]
pub trait DocumentRepository: Send + Sync {
    async fn create(&self, workspace_id: i64, name: &str, folder_id: Option<i64>) -> Result<i64>;
    async fn entry_slug_available(
        &self,
        workspace_id: i64,
        slug: &str,
        except: Option<i64>,
    ) -> Result<bool>;
    async fn get(&self, id: i64) -> Result<Document>;
    async fn update(&self, id: i64, name: &str, content: &str) -> Result<()>;
    async fn delete(&self, id: i64) -> Result<()>;
    async fn move_to(&self, id: i64, folder_id: Option<i64>) -> Result<()>;
}
