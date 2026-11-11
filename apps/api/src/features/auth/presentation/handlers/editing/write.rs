use super::helpers::{kind, now};
use crate::{
    error::ApiError,
    features::{
        auth::{domain::User, presentation::AuthState},
        editing::{app::usecases, domain::LEASE_SECONDS},
    },
};
use api_contract::EditingState;
use axum::{
    Extension, Json,
    extract::{Path, State},
};
use std::sync::Arc;

type ResultState = Result<Json<EditingState>, ApiError>;
type EditPath = Path<(String, i64)>;
type RepoState = State<Arc<AuthState>>;

#[utoipa::path(post, path="/api/v1/editing/{kind}/{id}", params(("kind"=String,Path),("id"=i64,Path)), responses((status=200,body=EditingState),(status=409,body=api_contract::ApiError)))]
pub async fn acquire(
    State(s): RepoState,
    Extension(u): Extension<User>,
    Path((k, id)): EditPath,
) -> ResultState {
    acquire_for(s, u, k, id, false).await
}

#[utoipa::path(post, path="/api/v1/editing/{kind}/{id}/renew", params(("kind"=String,Path),("id"=i64,Path)), responses((status=200,body=EditingState),(status=409,body=api_contract::ApiError)))]
pub async fn renew(
    State(s): RepoState,
    Extension(u): Extension<User>,
    Path((k, id)): EditPath,
) -> ResultState {
    acquire_for(s, u, k, id, true).await
}

async fn acquire_for(s: Arc<AuthState>, u: User, k: String, id: i64, renew: bool) -> ResultState {
    let n = now();
    if !usecases::acquire(
        s.editing.as_ref(),
        kind(&k)?,
        id,
        &u.id,
        n,
        n + LEASE_SECONDS,
    )
    .await
    .map_err(ApiError::Internal)?
    {
        let state = usecases::state(s.editing.as_ref(), &k, id, &u.id, n)
            .await
            .map_err(ApiError::Internal)?;
        let message = state
            .editor
            .map(|editor| format!("{} já está editando este arquivo.", editor.name))
            .unwrap_or_else(|| {
                if renew {
                    "Seu modo de edição expirou ou foi interrompido.".into()
                } else {
                    "Outra pessoa já está editando este arquivo.".into()
                }
            });
        return Err(ApiError::Conflict(message));
    }
    Ok(Json(
        usecases::state(s.editing.as_ref(), &k, id, &u.id, n)
            .await
            .map_err(ApiError::Internal)?,
    ))
}

#[utoipa::path(delete, path="/api/v1/editing/{kind}/{id}", params(("kind"=String,Path),("id"=i64,Path)), responses((status=204,description="Modo de edição liberado")))]
pub async fn release(
    State(s): RepoState,
    Extension(u): Extension<User>,
    Path((k, id)): EditPath,
) -> Result<axum::http::StatusCode, ApiError> {
    usecases::release(s.editing.as_ref(), kind(&k)?, id, &u.id)
        .await
        .map_err(ApiError::Internal)?;
    Ok(axum::http::StatusCode::NO_CONTENT)
}

#[utoipa::path(post, path="/api/v1/editing/{kind}/{id}/interrupt", params(("kind"=String,Path),("id"=i64,Path)), responses((status=204,description="Modo de edição interrompido")))]
pub async fn interrupt(
    State(s): RepoState,
    Path((k, id)): EditPath,
) -> Result<axum::http::StatusCode, ApiError> {
    usecases::interrupt(s.editing.as_ref(), kind(&k)?, id)
        .await
        .map_err(ApiError::Internal)?;
    Ok(axum::http::StatusCode::NO_CONTENT)
}
