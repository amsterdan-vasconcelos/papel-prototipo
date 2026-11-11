mod create;
mod delete;
mod get;
mod helpers;
mod move_to;
mod update;

use crate::features::table::infra::TursoTableRepository;
use anyhow::Result;
use turso::Connection;

pub(super) use create::create;
pub(super) use delete::delete;
pub(super) use get::get;
pub(super) use move_to::move_to;
pub(super) use update::update;

pub(super) async fn ensure_folder(c: &Connection, workspace: i64, folder: i64) -> Result<()> {
    helpers::ensure_folder(c, workspace, folder).await
}
