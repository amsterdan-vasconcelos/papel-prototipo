use super::helpers::{kind, now};
use crate::{
    error::ApiError,
    features::{
        auth::{domain::User, presentation::AuthState},
        editing::app::usecases,
    },
};
use api_contract::{EditingLease, EditingState};
use axum::{
    Extension, Json,
    extract::{Path, State},
};
use std::sync::Arc;

#[utoipa::path(get, path="/api/v1/workspaces/{workspace_id}/editing", params(("workspace_id"=i64,Path)), responses((status=200,body=Vec<EditingLease>)))]
pub async fn user_leases(
    State(s): State<Arc<AuthState>>,
    Extension(u): Extension<User>,
    Path(workspace_id): Path<i64>,
) -> Result<Json<Vec<EditingLease>>, ApiError> {
    Ok(Json(
        usecases::user_leases(s.editing.as_ref(), workspace_id, &u.id, now())
            .await
            .map_err(ApiError::Internal)?,
    ))
}

#[utoipa::path(get, path="/api/v1/editing/{kind}/{id}", params(("kind"=String,Path),("id"=i64,Path)), responses((status=200,body=EditingState),(status=404,body=api_contract::ApiError)))]
pub async fn get_state(
    State(s): State<Arc<AuthState>>,
    Extension(u): Extension<User>,
    Path((k, id)): Path<(String, i64)>,
) -> Result<Json<EditingState>, ApiError> {
    Ok(Json(
        usecases::state(s.editing.as_ref(), kind(&k)?, id, &u.id, now())
            .await
            .map_err(ApiError::Internal)?,
    ))
}
