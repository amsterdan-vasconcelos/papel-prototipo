mod columns;
mod load;
mod repository;
mod rows;
mod schema;
mod seed;
mod summaries;
#[cfg(test)]
mod tests;

use anyhow::{Context, Result};
use std::{fs, path::Path};
use turso::{Builder, Database};

pub struct TursoTableRepository {
    pub(crate) database: Database,
}

impl TursoTableRepository {
    pub async fn open(path: impl AsRef<Path>) -> Result<Self> {
        let path = path.as_ref();
        if let Some(parent) = path
            .parent()
            .filter(|parent| !parent.as_os_str().is_empty())
        {
            fs::create_dir_all(parent).with_context(|| {
                format!(
                    "não foi possível criar a pasta do banco {}",
                    parent.display()
                )
            })?;
        }
        let database = Builder::new_local(path.to_string_lossy().as_ref())
            .build()
            .await
            .context("falha ao abrir o banco Turso")?;
        let repository = Self { database };
        schema::initialize(&repository.database).await?;
        crate::features::auth::infra::initialize(&repository.database).await?;
        crate::features::editing::infra::initialize(&repository.database).await?;
        Ok(repository)
    }
}
