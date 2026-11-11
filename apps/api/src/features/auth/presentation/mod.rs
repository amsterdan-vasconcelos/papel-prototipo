use crate::features::{
    auth::app::interfaces::{AuthRepository, VerificationEmail},
    editing::app::interfaces::EditingRepository,
};
use axum::{
    Router,
    routing::{get, post},
};
use std::sync::Arc;
pub mod guard;
pub(crate) mod handlers;

#[derive(utoipa::OpenApi)]
#[openapi(
    paths(
        handlers::signup::register,
        handlers::signup::verify,
        handlers::signup::resend,
        handlers::session::login,
        handlers::session::me,
        handlers::session::logout,
        handlers::sharing::invitations::inbox,
        handlers::sharing::invitations::accept_invitation,
        handlers::sharing::invitations::decline_invitation,
        handlers::sharing::invitations::create_invitation,
        handlers::sharing::members::list_members,
        handlers::sharing::members::update_member,
        handlers::sharing::members::remove_member,
        handlers::ownership::transfer_ownership,
        handlers::editing::read::get_state,
        handlers::editing::read::user_leases,
        handlers::editing::write::acquire,
        handlers::editing::write::renew,
        handlers::editing::write::release,
        handlers::editing::write::interrupt
    ),
    components(schemas(api_contract::ApiError))
)]
pub(crate) struct OpenApiDoc;

#[derive(Clone)]
pub struct AuthState {
    pub repo: Arc<dyn AuthRepository>,
    pub email: Arc<dyn VerificationEmail>,
    pub editing: Arc<dyn EditingRepository>,
}

pub fn router(state: AuthState) -> Router {
    Router::new()
        .route("/api/v1/auth/register", post(handlers::register))
        .route("/api/v1/auth/verify-email", post(handlers::verify))
        .route("/api/v1/auth/resend-verification", post(handlers::resend))
        .route("/api/v1/auth/login", post(handlers::login))
        .route("/api/v1/auth/logout", post(handlers::logout))
        .route("/api/v1/auth/me", get(handlers::me))
        .route("/api/v1/auth/invitations", get(handlers::inbox))
        .route(
            "/api/v1/workspaces/{workspace_id}/editing",
            get(handlers::editing::read::user_leases),
        )
        .route(
            "/api/v1/auth/invitations/{id}/accept",
            post(handlers::accept_invitation),
        )
        .route(
            "/api/v1/auth/invitations/{id}/decline",
            post(handlers::decline_invitation),
        )
        .route(
            "/api/v1/workspaces/{workspace_id}/invitations",
            post(handlers::create_invitation),
        )
        .route(
            "/api/v1/workspaces/{workspace_id}/members",
            get(handlers::list_members),
        )
        .route(
            "/api/v1/workspaces/{workspace_id}/members/{user_id}",
            axum::routing::put(handlers::update_member).delete(handlers::remove_member),
        )
        .route(
            "/api/v1/workspaces/{workspace_id}/transfer-ownership",
            post(handlers::transfer_ownership),
        )
        .route(
            "/api/v1/editing/{kind}/{id}",
            get(handlers::editing::get_state)
                .post(handlers::editing::acquire)
                .delete(handlers::editing::release),
        )
        .route(
            "/api/v1/editing/{kind}/{id}/renew",
            post(handlers::editing::renew),
        )
        .route(
            "/api/v1/editing/{kind}/{id}/interrupt",
            post(handlers::editing::interrupt),
        )
        .with_state(Arc::new(state))
}
