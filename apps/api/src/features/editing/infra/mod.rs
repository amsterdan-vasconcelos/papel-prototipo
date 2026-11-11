mod turso;

use ::turso::Database;
use anyhow::Result;

pub async fn initialize(database: &Database) -> Result<()> {
    let c = database.connect()?;
    c.execute("CREATE TABLE IF NOT EXISTS resource_edit_locks (kind TEXT NOT NULL CHECK(kind IN ('table','document')), resource_id INTEGER NOT NULL, user_id TEXT NOT NULL, started_at INTEGER NOT NULL, expires_at INTEGER NOT NULL, PRIMARY KEY(kind,resource_id))", ()).await?;
    Ok(())
}
