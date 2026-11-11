use super::AuthState;
use crate::{error::ApiError, features::auth::app::usecases};
use axum::{
    body::Body,
    extract::State,
    http::{Method, Request, header::AUTHORIZATION},
    middleware::Next,
    response::{IntoResponse, Response},
};
use std::sync::Arc;

mod authorization;
use authorization::{authorize_workspace, public};

pub async fn authorize(
    State(state): State<Arc<AuthState>>,
    mut request: Request<Body>,
    next: Next,
) -> Response {
    let path = request.uri().path();
    if public(path) || request.method() == Method::OPTIONS {
        return next.run(request).await;
    }
    let Some(token) = session_token(request.headers()) else {
        return ApiError::Unauthorized.into_response();
    };
    let user = match usecases::current_user(state.repo.as_ref(), &token).await {
        Ok(Some(user)) => user,
        _ => return ApiError::Unauthorized.into_response(),
    };
    if let Err(error) = authorize_workspace(&state, path, request.method(), &user).await {
        return error.into_response();
    }
    request.extensions_mut().insert(user);
    next.run(request).await
}

fn session_token(headers: &axum::http::HeaderMap) -> Option<String> {
    headers
        .get(AUTHORIZATION)
        .and_then(|value| value.to_str().ok())
        .and_then(|value| value.strip_prefix("Bearer "))
        .map(str::to_owned)
        .or_else(|| {
            headers
                .get(axum::http::header::COOKIE)?
                .to_str()
                .ok()?
                .split(';')
                .find_map(|part| {
                    part.trim()
                        .strip_prefix("fluxo_session=")
                        .map(str::to_owned)
                })
        })
}
