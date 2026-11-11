use anyhow::Result;
use api_contract::{EditingLease, EditingState};

#[async_trait::async_trait]
pub trait EditingRepository: Send + Sync {
    async fn user_leases(&self, workspace: i64, user: &str, now: i64) -> Result<Vec<EditingLease>>;
    async fn state(&self, kind: &str, id: i64, viewer: &str, now: i64) -> Result<EditingState>;
    async fn acquire(
        &self,
        kind: &str,
        id: i64,
        user: &str,
        now: i64,
        expires: i64,
    ) -> Result<bool>;
    async fn release(&self, kind: &str, id: i64, user: &str) -> Result<()>;
    async fn interrupt(&self, kind: &str, id: i64) -> Result<()>;
}
