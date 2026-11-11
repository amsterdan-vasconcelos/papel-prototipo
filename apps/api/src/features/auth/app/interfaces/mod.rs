use crate::features::auth::domain::User;
use anyhow::Result;

#[async_trait::async_trait]
pub trait AuthRepository: Send + Sync {
    async fn register(&self, user: &User, password_hash: &str) -> Result<()>;
    async fn login_record(&self, email: &str) -> Result<Option<(User, String)>>;
    async fn verification_target(&self, email: &str) -> Result<Option<(User, bool)>>;
    async fn save_verification(&self, email: &str, hash: &str, expires: i64) -> Result<()>;
    async fn verify_email(&self, hash: &str, now: i64) -> Result<User>;
    async fn create_session(&self, id: &str, user: &str, hash: &str, expires: i64) -> Result<()>;
    async fn session_user(&self, hash: &str, now: i64) -> Result<Option<User>>;
    async fn revoke_session(&self, hash: &str, now: i64) -> Result<()>;
    async fn workspace_role(&self, user: &str, workspace: i64) -> Result<Option<String>>;
    async fn resource_workspace(&self, kind: &str, id: i64) -> Result<Option<i64>>;
    async fn is_invitee(&self, invitation: &str, user: &str) -> Result<bool>;
    async fn create_invitation(
        &self,
        workspace: i64,
        inviter: &str,
        email: &str,
        now: i64,
    ) -> Result<String>;
    async fn invitations(
        &self,
        user: &str,
        now: i64,
    ) -> Result<Vec<crate::features::auth::domain::Invitation>>;
    async fn respond_invitation(&self, id: &str, user: &str, accept: bool, now: i64) -> Result<()>;
    async fn change_role(&self, workspace: i64, target: &str, role: &str, now: i64) -> Result<()>;
    async fn transfer_ownership(&self, workspace: i64, owner: &str, target: &str) -> Result<()>;
    async fn remove_member(&self, workspace: i64, target: &str) -> Result<()>;
    async fn members(&self, workspace: i64) -> Result<Vec<crate::features::auth::domain::Member>>;
}

#[async_trait::async_trait]
pub trait VerificationEmail: Send + Sync {
    async fn send(&self, email: &str, name: &str, token: &str) -> Result<()>;
}
