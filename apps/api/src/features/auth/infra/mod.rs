mod resend;
mod turso;

use anyhow::Result;

pub async fn initialize(database: &::turso::Database) -> Result<()> {
    turso::initialize(database).await
}

pub use resend::ResendVerificationEmail;
