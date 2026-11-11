use super::{sessions, sharing, users};
use crate::features::{
    auth::{
        app::interfaces::AuthRepository,
        domain::{Invitation, User},
    },
    table::infra::TursoTableRepository,
};
use anyhow::Result;

#[async_trait::async_trait]
impl AuthRepository for TursoTableRepository {
    async fn register(&self, u: &User, h: &str) -> Result<()> {
        users::register(self, u, h).await
    }
    async fn login_record(&self, e: &str) -> Result<Option<(User, String)>> {
        users::login_record(self, e).await
    }
    async fn verification_target(&self, e: &str) -> Result<Option<(User, bool)>> {
        users::verification_target(self, e).await
    }
    async fn save_verification(&self, e: &str, h: &str, x: i64) -> Result<()> {
        users::save_verification(self, e, h, x).await
    }
    async fn verify_email(&self, h: &str, n: i64) -> Result<User> {
        users::verify_email(self, h, n).await
    }
    async fn create_session(&self, i: &str, u: &str, h: &str, x: i64) -> Result<()> {
        sessions::create(self, i, u, h, x).await
    }
    async fn session_user(&self, h: &str, n: i64) -> Result<Option<User>> {
        sessions::find_user(self, h, n).await
    }
    async fn revoke_session(&self, h: &str, n: i64) -> Result<()> {
        sessions::revoke(self, h, n).await
    }
    async fn workspace_role(&self, u: &str, w: i64) -> Result<Option<String>> {
        sharing::workspace_role(self, u, w).await
    }
    async fn resource_workspace(&self, k: &str, i: i64) -> Result<Option<i64>> {
        sharing::resource_workspace(self, k, i).await
    }
    async fn is_invitee(&self, i: &str, u: &str) -> Result<bool> {
        sharing::is_invitee(self, i, u).await
    }
    async fn create_invitation(&self, w: i64, a: &str, e: &str, n: i64) -> Result<String> {
        sharing::create_invitation(self, w, a, e, n).await
    }
    async fn invitations(&self, u: &str, n: i64) -> Result<Vec<Invitation>> {
        sharing::invitations(self, u, n).await
    }
    async fn respond_invitation(&self, i: &str, u: &str, a: bool, n: i64) -> Result<()> {
        sharing::respond_invitation(self, i, u, a, n).await
    }
    async fn change_role(&self, w: i64, t: &str, r: &str, _n: i64) -> Result<()> {
        sharing::change_role(self, w, t, r).await
    }
    async fn remove_member(&self, w: i64, t: &str) -> Result<()> {
        sharing::remove_member(self, w, t).await
    }
    async fn transfer_ownership(&self, w: i64, o: &str, t: &str) -> Result<()> {
        sharing::transfer_ownership(self, w, o, t).await
    }
    async fn members(&self, w: i64) -> Result<Vec<crate::features::auth::domain::Member>> {
        sharing::members(self, w).await
    }
}
