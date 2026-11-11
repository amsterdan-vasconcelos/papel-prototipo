use super::super::super::AuthState;
use super::{check_membership, parse_id};
use crate::{
    error::ApiError,
    features::{auth::domain::User, editing::app::usecases},
};
use axum::http::Method;

pub(super) async fn authorize_resource(
    state: &AuthState,
    parts: &[&str],
    method: &Method,
    user: &User,
) -> Result<(), ApiError> {
    let Some(kind) = parts
        .get(2)
        .filter(|k| ["folders", "tables", "documents"].contains(k))
    else {
        return Err(ApiError::NotFound("endpoint não encontrado".into()));
    };
    let id = parse_id(parts.get(3).unwrap_or(&""), "item não encontrado")?;
    let workspace = state
        .repo
        .resource_workspace(kind.trim_end_matches('s'), id)
        .await
        .map_err(ApiError::Internal)?
        .ok_or_else(|| ApiError::NotFound("item não encontrado".into()))?;
    check_membership(state, user, workspace, method != Method::GET, false).await?;
    if edits_file_content(parts, kind, method) {
        check_edit_lock(state, user, kind.trim_end_matches('s'), id).await?;
    }
    Ok(())
}

fn edits_file_content(parts: &[&str], kind: &str, method: &Method) -> bool {
    match kind {
        "tables" => parts
            .get(4)
            .is_some_and(|part| ["cells", "columns", "rows", "summaries"].contains(part)),
        "documents" => parts.len() == 4 && *method == Method::PUT,
        _ => false,
    }
}

async fn check_edit_lock(
    state: &AuthState,
    user: &User,
    kind: &str,
    id: i64,
) -> Result<(), ApiError> {
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs() as i64;
    let lock = usecases::state(state.editing.as_ref(), kind, id, &user.id, now)
        .await
        .map_err(ApiError::Internal)?;
    if lock.is_current_user_editing {
        return Ok(());
    }
    let message = lock
        .editor
        .map(|editor| format!("{} está editando este arquivo.", editor.name))
        .unwrap_or_else(|| "Ative o modo de edição antes de salvar alterações.".into());
    Err(ApiError::Conflict(message))
}
