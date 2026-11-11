use crate::features::{
    document::{app::interfaces::DocumentRepository, domain::Document},
    table::app::error::{ApplicationError, Result},
};

pub async fn create(
    repo: &dyn DocumentRepository,
    workspace_id: i64,
    name: String,
    folder_id: Option<i64>,
) -> Result<i64> {
    let name = valid_name(name)?;
    ensure_name_available(repo, workspace_id, &name, None).await?;
    repo.create(workspace_id, &name, folder_id)
        .await
        .map_err(ApplicationError::Internal)
}

pub async fn get(repo: &dyn DocumentRepository, id: i64) -> Result<Document> {
    repo.get(id).await.map_err(ApplicationError::Internal)
}

pub async fn update(
    repo: &dyn DocumentRepository,
    id: i64,
    name: String,
    content: String,
) -> Result<()> {
    let name = valid_name(name)?;
    let document = repo.get(id).await.map_err(ApplicationError::Internal)?;
    ensure_name_available(repo, document.workspace_id, &name, Some(id)).await?;
    repo.update(id, &name, &content)
        .await
        .map_err(ApplicationError::Internal)
}

pub async fn delete(repo: &dyn DocumentRepository, id: i64) -> Result<()> {
    repo.delete(id).await.map_err(ApplicationError::Internal)
}

pub async fn move_to(repo: &dyn DocumentRepository, id: i64, folder_id: Option<i64>) -> Result<()> {
    repo.move_to(id, folder_id)
        .await
        .map_err(ApplicationError::Internal)
}

fn valid_name(name: String) -> Result<String> {
    let name = name.trim().to_owned();
    if name.is_empty() || name.chars().count() > 64 || api_contract::slugify(&name).is_empty() {
        return Err(ApplicationError::Validation(
            "nome deve ter entre 1 e 64 caracteres e conter letras ou números".to_owned(),
        ));
    }
    Ok(name)
}

async fn ensure_name_available(
    repo: &dyn DocumentRepository,
    workspace: i64,
    name: &str,
    except: Option<i64>,
) -> Result<()> {
    let available = repo
        .entry_slug_available(workspace, &api_contract::slugify(name), except)
        .await
        .map_err(ApplicationError::Internal)?;
    if available {
        Ok(())
    } else {
        Err(ApplicationError::Conflict(
            "já existe um item com esse nome neste workspace".to_owned(),
        ))
    }
}
