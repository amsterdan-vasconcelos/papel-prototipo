mod repository;
mod schema;
mod sessions;
mod sharing;
mod users;

use ::turso::Database;
use anyhow::Result;

pub(super) async fn initialize(database: &Database) -> Result<()> {
    schema::initialize(database).await
}
