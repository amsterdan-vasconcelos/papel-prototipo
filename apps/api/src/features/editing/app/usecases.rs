use super::interfaces::EditingRepository;
use anyhow::Result;
use api_contract::{EditingLease, EditingState};

pub async fn user_leases(
    repo: &dyn EditingRepository,
    workspace: i64,
    user: &str,
    now: i64,
) -> Result<Vec<EditingLease>> {
    repo.user_leases(workspace, user, now).await
}

pub async fn state(
    repo: &dyn EditingRepository,
    kind: &str,
    id: i64,
    user: &str,
    now: i64,
) -> Result<EditingState> {
    repo.state(kind, id, user, now).await
}

pub async fn acquire(
    repo: &dyn EditingRepository,
    kind: &str,
    id: i64,
    user: &str,
    now: i64,
    expires: i64,
) -> Result<bool> {
    repo.acquire(kind, id, user, now, expires).await
}

pub async fn release(repo: &dyn EditingRepository, kind: &str, id: i64, user: &str) -> Result<()> {
    repo.release(kind, id, user).await
}

pub async fn interrupt(repo: &dyn EditingRepository, kind: &str, id: i64) -> Result<()> {
    repo.interrupt(kind, id).await
}
